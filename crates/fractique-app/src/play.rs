#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use crate::store::{Event, PRODUCT, Price, Problem};

// BillingClient.BillingResponseCode
const DISCONNECTED: i32 = -1;
const OK: i32 = 0;
const CANCELLED: i32 = 1;
const UNAVAILABLE: i32 = 2;
const NO_BILLING: i32 = 3;
const NOT_FOR_SALE: i32 = 4;
const ALREADY_OWNED: i32 = 7;
const NETWORK: i32 = 12;

// Why the purchases are asked for: at the start, for "Restore purchases", or because Play says it is owned already.
const START: &str = "start";
const RESTORE: &str = "restore";
const OWNED: &str = "owned";

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
struct Answer {
    op: String,
    arg: String,
    code: i32,
    shown: String,
    plain: String,
    purchases: Vec<Bought>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
struct Bought {
    ids: Vec<String>,
    // False while it waits for its payment.
    paid: bool,
    acknowledged: bool,
    token: String,
}

#[derive(PartialEq, Debug, Default)]
struct Outcome {
    event: Option<Event>,
    ask: Vec<(&'static str, String)>,
    // What the device remembers from now on.
    owned: Option<bool>,
}

impl From<Event> for Outcome {
    fn from(event: Event) -> Self {
        Self {
            event: Some(event),
            ..Self::default()
        }
    }
}

fn failed(code: i32) -> Event {
    match code {
        CANCELLED => Event::Cancelled,
        NO_BILLING => Event::Failed(Problem::NotAllowed),
        DISCONNECTED | UNAVAILABLE | NOT_FOR_SALE | NETWORK => Event::Failed(Problem::NoProduct),
        _ => Event::Failed(Problem::Told(String::new())),
    }
}

fn outcome(answer: &Answer) -> Outcome {
    let ours = || {
        answer
            .purchases
            .iter()
            .filter(|bought| bought.ids.iter().any(|id| id == PRODUCT))
    };
    if answer.code == OK && ours().any(|bought| bought.paid) {
        return Outcome {
            event: Some(Event::Owned),
            ask: ours()
                .filter(|bought| bought.paid && !bought.acknowledged)
                .map(|bought| ("acknowledge", bought.token.clone()))
                .collect(),
            owned: Some(true),
        };
    }
    let waits = answer.code == OK && ours().next().is_some();
    match (answer.op.as_str(), answer.arg.as_str(), answer.code) {
        ("product", _, OK) if !answer.plain.is_empty() => Event::Product(Price {
            shown: answer.shown.clone(),
            plain: answer.plain.clone(),
        })
        .into(),
        ("product", _, OK) => Event::Failed(Problem::NoProduct).into(),
        ("product", _, code) => failed(code).into(),
        // A purchase given back is forgotten, but never because Play did not answer.
        ("purchases", START, OK) => Outcome {
            owned: Some(false),
            ..Outcome::default()
        },
        ("purchases", START, _) => Outcome::default(),
        ("purchases" | "updated", _, OK) if waits => Event::Failed(Problem::Deferred).into(),
        ("purchases", RESTORE, OK) => Event::Restored.into(),
        ("purchases", _, OK) => Event::Failed(Problem::Told(String::new())).into(),
        ("purchases", _, code) => failed(code).into(),
        ("buy" | "updated", _, OK) => Outcome::default(),
        ("buy" | "updated", _, ALREADY_OWNED) => Outcome {
            ask: vec![("purchases", OWNED.to_owned())],
            ..Outcome::default()
        },
        ("buy" | "updated", _, code) => failed(code).into(),
        ("lost", ..) => Event::Cancelled.into(),
        _ => Outcome::default(),
    }
}

#[cfg(target_os = "android")]
pub use java::open;

#[cfg(target_os = "android")]
mod java {
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock, PoisonError, mpsc};

    use eframe::egui;
    use jni::objects::{Global, JClass, JObject, JString, JValue};
    use jni::{Env, EnvUnowned, JavaVM, NativeMethod, jni_sig, jni_str};

    use super::{Answer, NO_BILLING, RESTORE, START, failed, outcome};
    use crate::store::{Backend, Event, PRODUCT, Store};

    type Call<T> = jni::errors::Result<T>;

    struct Link {
        events: mpsc::Sender<Event>,
        ctx: egui::Context,
    }

    static LINK: Mutex<Option<Link>> = Mutex::new(None);
    static CLASS: OnceLock<Global<JClass<'static>>> = OnceLock::new();

    fn post(event: Event) {
        if let Some(link) = &*LINK.lock().unwrap_or_else(PoisonError::into_inner) {
            let _ = link.events.send(event);
            link.ctx.request_repaint();
        }
    }

    fn mark() -> Option<PathBuf> {
        Some(crate::ANDROID.get()?.internal_data_path()?.join("fractique-pro"))
    }

    fn remember(owned: bool) {
        let Some(path) = mark() else {
            return;
        };
        let _ = if owned {
            std::fs::write(path, PRODUCT)
        } else {
            std::fs::remove_file(path)
        };
    }

    extern "system" fn said<'a>(mut env: EnvUnowned<'a>, _class: JClass<'a>, text: JString<'a>) {
        env.with_env(|env| -> Call<()> {
            let text = text.try_to_string(env)?;
            let Ok(answer) = serde_json::from_str::<Answer>(&text) else {
                return Ok(());
            };
            if answer.code != super::OK {
                crate::note(&format!("play: {text}"));
            }
            let outcome = outcome(&answer);
            if let Some(owned) = outcome.owned {
                remember(owned);
            }
            for (op, arg) in &outcome.ask {
                put(env, op, arg)?;
            }
            if let Some(event) = outcome.event {
                post(event);
            }
            Ok(())
        })
        .resolve::<jni::errors::LogErrorAndDefault>()
    }

    // The class lies in the package's own dex, which only the activity's loader knows.
    fn load(env: &mut Env<'_>, activity: &JObject<'_>) -> Call<Global<JClass<'static>>> {
        let loader = env
            .call_method(
                activity,
                jni_str!("getClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let name = env.new_string("app.fractique.Billing")?;
        let class = env
            .call_method(
                &loader,
                jni_str!("loadClass"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                &[JValue::Object(&name)],
            )?
            .l()?;
        let class = env.cast_local::<JClass>(class)?;
        // SAFETY: `said` is a static native method that takes a string and gives nothing back.
        unsafe {
            let native = NativeMethod::from_raw_parts(
                jni_str!("said"),
                jni_str!("(Ljava/lang/String;)V"),
                said as *mut std::ffi::c_void,
            );
            env.register_native_methods(&class, &[native])?;
        }
        env.new_global_ref(&class)
    }

    fn put(env: &mut Env<'_>, op: &str, arg: &str) -> Call<()> {
        let app = crate::ANDROID.get().ok_or(jni::errors::Error::NullPtr("the app"))?;
        // SAFETY: the pointer is the activity's own object, which outlives this call.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        let class = match CLASS.get() {
            Some(class) => class,
            None => {
                let class = load(env, &activity)?;
                CLASS.get_or_init(|| class)
            }
        };
        let (op, arg) = (env.new_string(op)?, env.new_string(arg)?);
        env.call_static_method(
            class,
            jni_str!("ask"),
            jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Object(&activity), JValue::Object(&op), JValue::Object(&arg)],
        )?;
        Ok(())
    }

    fn ask(op: &str, arg: &str) -> bool {
        let Some(app) = crate::ANDROID.get() else {
            return false;
        };
        // SAFETY: the activity gives the pointer of the Java machine it runs in, which lives as long as the app.
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
        let asked: Call<()> = vm.attach_current_thread(|env| {
            let asked = put(env, op, arg);
            if asked.is_err() {
                env.exception_clear();
            }
            asked
        });
        if let Err(error) = &asked {
            crate::note(&format!("play: {op}: {error}"));
        }
        asked.is_ok()
    }

    struct Google;

    impl Google {
        fn ask(&self, op: &str, arg: &str) {
            if !ask(op, arg) {
                post(failed(NO_BILLING));
            }
        }
    }

    impl Backend for Google {
        fn load(&mut self) {
            self.ask("product", PRODUCT);
        }

        fn buy(&mut self) {
            self.ask("buy", PRODUCT);
        }

        fn restore(&mut self) {
            self.ask("purchases", RESTORE);
        }
    }

    pub fn open(ctx: &egui::Context) -> Store {
        let (sender, events) = mpsc::channel();
        *LINK.lock().unwrap_or_else(PoisonError::into_inner) = Some(Link {
            events: sender,
            ctx: ctx.clone(),
        });
        let owned = mark().is_some_and(|path| path.exists());
        let store = Store::new(owned, events, Box::new(Google));
        // Also with the purchase remembered: it may have been given back, or not be acknowledged yet.
        ask("purchases", START);
        store
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(op: &str, arg: &str, code: i32, purchases: &[Bought]) -> Outcome {
        outcome(&Answer {
            op: op.to_owned(),
            arg: arg.to_owned(),
            code,
            purchases: purchases.to_vec(),
            ..Answer::default()
        })
    }

    fn pro(paid: bool, acknowledged: bool) -> Bought {
        Bought {
            ids: vec![PRODUCT.to_owned()],
            paid,
            acknowledged,
            token: "token".to_owned(),
        }
    }

    const ERRORS: [i32; 7] = [DISCONNECTED, UNAVAILABLE, NO_BILLING, 5, 6, 8, NETWORK];

    #[test]
    fn a_paid_purchase_is_owned_and_acknowledged_once() {
        for (op, arg) in [
            ("updated", ""),
            ("purchases", START),
            ("purchases", RESTORE),
            ("purchases", OWNED),
        ] {
            let new = answer(op, arg, OK, &[pro(true, false)]);
            assert_eq!(new.event, Some(Event::Owned));
            assert_eq!(new.ask, [("acknowledge", "token".to_owned())]);
            assert_eq!(new.owned, Some(true));
            let old = answer(op, arg, OK, &[pro(true, true)]);
            assert_eq!((old.event, old.ask.len()), (Some(Event::Owned), 0));
        }
    }

    #[test]
    fn another_product_unlocks_nothing() {
        let other = Bought {
            ids: vec!["app.fractique.tip".to_owned()],
            ..pro(true, false)
        };
        assert_eq!(
            answer("updated", "", OK, std::slice::from_ref(&other)),
            Outcome::default()
        );
        assert_eq!(answer("purchases", RESTORE, OK, &[other]).event, Some(Event::Restored));
    }

    #[test]
    fn a_purchase_waiting_for_its_payment_is_not_owned() {
        for (op, arg) in [("updated", ""), ("purchases", RESTORE), ("purchases", OWNED)] {
            let waits = answer(op, arg, OK, &[pro(false, false)]);
            assert_eq!(waits, Event::Failed(Problem::Deferred).into());
        }
        assert_eq!(answer("purchases", START, OK, &[pro(false, false)]).event, None);
    }

    #[test]
    fn a_purchase_given_back_is_forgotten_but_not_for_an_error() {
        let gone = answer("purchases", START, OK, &[]);
        assert_eq!((gone.event, gone.owned), (None, Some(false)));
        for code in ERRORS {
            assert_eq!(answer("purchases", START, code, &[]), Outcome::default());
            assert_eq!(answer("purchases", RESTORE, code, &[]).owned, None);
        }
    }

    #[test]
    fn every_way_a_purchase_can_end_is_told() {
        assert_eq!(answer("buy", PRODUCT, OK, &[]), Outcome::default());
        for op in ["buy", "updated"] {
            assert_eq!(answer(op, "", CANCELLED, &[]).event, Some(Event::Cancelled));
            let owned = answer(op, "", ALREADY_OWNED, &[]);
            assert_eq!(owned.ask, [("purchases", OWNED.to_owned())]);
            for code in ERRORS {
                assert!(matches!(answer(op, "", code, &[]).event, Some(Event::Failed(_))));
            }
        }
        assert!(matches!(
            answer("purchases", OWNED, OK, &[]).event,
            Some(Event::Failed(_))
        ));
        assert_eq!(answer("purchases", RESTORE, OK, &[]).event, Some(Event::Restored));
        assert_eq!(answer("lost", "", DISCONNECTED, &[]).event, Some(Event::Cancelled));
    }

    #[test]
    fn the_price_is_read_as_java_writes_it() {
        let text =
            r#"{"op":"product","arg":"app.fractique.pro","code":0,"note":"","shown":"4,99 €","plain":"4.99 EUR"}"#;
        let price = outcome(&serde_json::from_str(text).unwrap());
        assert_eq!(
            price.event,
            Some(Event::Product(Price {
                shown: "4,99 €".to_owned(),
                plain: "4.99 EUR".to_owned(),
            }))
        );
        let none = answer("product", PRODUCT, OK, &[]);
        assert_eq!(none, Event::Failed(Problem::NoProduct).into());
        let text = r#"{"op":"updated","arg":"","code":0,"note":"","purchases":[{"ids":["app.fractique.pro"],"paid":true,"acknowledged":false,"token":"t"}]}"#;
        let bought = outcome(&serde_json::from_str(text).unwrap());
        assert_eq!(bought.ask, [("acknowledge", "t".to_owned())]);
    }
}
