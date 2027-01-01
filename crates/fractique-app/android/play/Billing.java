package app.fractique;

import android.app.Activity;
import android.os.Handler;
import android.os.Looper;
import com.android.billingclient.api.AcknowledgePurchaseParams;
import com.android.billingclient.api.BillingClient;
import com.android.billingclient.api.BillingClient.BillingResponseCode;
import com.android.billingclient.api.BillingClient.ProductType;
import com.android.billingclient.api.BillingClientStateListener;
import com.android.billingclient.api.BillingFlowParams;
import com.android.billingclient.api.BillingResult;
import com.android.billingclient.api.PendingPurchasesParams;
import com.android.billingclient.api.ProductDetails;
import com.android.billingclient.api.ProductDetails.OneTimePurchaseOfferDetails;
import com.android.billingclient.api.Purchase;
import com.android.billingclient.api.QueryProductDetailsParams;
import com.android.billingclient.api.QueryPurchasesParams;
import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

// src/play.rs asks from any thread; Google Play is asked on the UI thread, and each answer goes back as JSON.
public final class Billing {
    private static final Handler UI = new Handler(Looper.getMainLooper());
    private static final int TRIES = 5;
    private static final List<Question> waiting = new ArrayList<>();
    private static BillingClient client;
    private static boolean connecting;

    private Billing() {}

    private static native void said(String answer);

    private interface Call {
        void run() throws Exception;
    }

    private static final class Question {
        final Activity activity;
        final String op;
        final String arg;

        Question(Activity activity, String op, String arg) {
            this.activity = activity;
            this.op = op;
            this.arg = arg;
        }

        void answer(int code, String note) {
            Billing.answer(op, arg, code, note, null, null);
        }

        void answer(BillingResult r) {
            answer(r.getResponseCode(), r.getDebugMessage());
        }

        // Nothing thrown here may reach the system: it becomes an answer.
        void safely(Call call) {
            try {
                call.run();
            } catch (Throwable e) {
                answer(BillingResponseCode.ERROR, e.toString());
            }
        }
    }

    public static void ask(final Activity activity, final String op, final String arg) {
        final Question q = new Question(activity, op, arg);
        UI.post(() -> q.safely(() -> connected(q)));
    }

    private static void connected(final Question q) {
        if (client == null) {
            client = BillingClient.newBuilder(q.activity.getApplicationContext())
                    .setListener((r, purchases) ->
                            answer("updated", "", r.getResponseCode(), r.getDebugMessage(), null, purchases))
                    .enablePendingPurchases(PendingPurchasesParams.newBuilder().enableOneTimeProducts().build())
                    .build();
        }
        if (client.isReady()) {
            put(q);
            return;
        }
        waiting.add(q);
        if (connecting) {
            return;
        }
        connecting = true;
        try {
            client.startConnection(new BillingClientStateListener() {
                @Override
                public void onBillingSetupFinished(final BillingResult r) {
                    UI.post(() -> settled(r.getResponseCode(), r.getDebugMessage()));
                }

                @Override
                public void onBillingServiceDisconnected() {
                    UI.post(() -> settled(BillingResponseCode.SERVICE_DISCONNECTED, "disconnected"));
                    answer("lost", "", BillingResponseCode.SERVICE_DISCONNECTED, "", null, null);
                }
            });
        } catch (Throwable e) {
            settled(BillingResponseCode.ERROR, e.toString());
        }
    }

    private static void settled(int code, String note) {
        connecting = false;
        List<Question> asked = new ArrayList<>(waiting);
        waiting.clear();
        for (final Question q : asked) {
            if (code == BillingResponseCode.OK) {
                q.safely(() -> put(q));
            } else {
                q.answer(code, note);
            }
        }
    }

    private static void put(final Question q) {
        switch (q.op) {
            case "product":
                client.queryProductDetailsAsync(product(q.arg), (r, found) -> q.safely(() -> {
                    List<ProductDetails> list = found.getProductDetailsList();
                    answer(q.op, q.arg, r.getResponseCode(), r.getDebugMessage(),
                            list.isEmpty() ? null : offer(list.get(0)), null);
                }));
                break;
            case "purchases":
                client.queryPurchasesAsync(
                        QueryPurchasesParams.newBuilder().setProductType(ProductType.INAPP).build(),
                        (r, purchases) ->
                                answer(q.op, q.arg, r.getResponseCode(), r.getDebugMessage(), null, purchases));
                break;
            case "buy":
                // The details are asked for anew: Play turns down a purchase begun with old ones.
                client.queryProductDetailsAsync(product(q.arg), (r, found) -> UI.post(() -> q.safely(() -> {
                    if (r.getResponseCode() != BillingResponseCode.OK) {
                        q.answer(r);
                    } else if (found.getProductDetailsList().isEmpty()) {
                        q.answer(BillingResponseCode.ITEM_UNAVAILABLE, "not for sale");
                    } else {
                        q.answer(client.launchBillingFlow(q.activity, flow(found.getProductDetailsList().get(0))));
                    }
                })));
                break;
            case "acknowledge":
                acknowledge(q, TRIES);
                break;
            default:
                q.answer(BillingResponseCode.DEVELOPER_ERROR, "no such question");
        }
    }

    // Google gives the money back for a purchase that is not acknowledged within three days.
    private static void acknowledge(final Question q, final int tries) {
        client.acknowledgePurchase(
                AcknowledgePurchaseParams.newBuilder().setPurchaseToken(q.arg).build(),
                r -> {
                    if (r.getResponseCode() == BillingResponseCode.OK || tries <= 1) {
                        q.answer(r);
                    } else {
                        UI.postDelayed(() -> q.safely(() -> acknowledge(q, tries - 1)), 10_000);
                    }
                });
    }

    private static QueryProductDetailsParams product(String id) {
        return QueryProductDetailsParams.newBuilder()
                .setProductList(Collections.singletonList(QueryProductDetailsParams.Product.newBuilder()
                        .setProductId(id)
                        .setProductType(ProductType.INAPP)
                        .build()))
                .build();
    }

    private static OneTimePurchaseOfferDetails offer(ProductDetails d) {
        OneTimePurchaseOfferDetails one = d.getOneTimePurchaseOfferDetails();
        List<OneTimePurchaseOfferDetails> all = d.getOneTimePurchaseOfferDetailsList();
        return one != null || all == null || all.isEmpty() ? one : all.get(0);
    }

    private static BillingFlowParams flow(ProductDetails d) {
        BillingFlowParams.ProductDetailsParams.Builder item =
                BillingFlowParams.ProductDetailsParams.newBuilder().setProductDetails(d);
        OneTimePurchaseOfferDetails offer = offer(d);
        if (offer != null && offer.getOfferToken() != null && !offer.getOfferToken().isEmpty()) {
            item.setOfferToken(offer.getOfferToken());
        }
        return BillingFlowParams.newBuilder()
                .setProductDetailsParamsList(Collections.singletonList(item.build()))
                .build();
    }

    private static void answer(
            String op, String arg, int code, String note, OneTimePurchaseOfferDetails offer, List<Purchase> purchases) {
        try {
            JSONObject o = new JSONObject();
            o.put("op", op).put("arg", arg).put("code", code).put("note", note == null ? "" : note);
            if (offer != null) {
                String amount = BigDecimal.valueOf(offer.getPriceAmountMicros(), 6)
                        .stripTrailingZeros()
                        .toPlainString();
                o.put("shown", offer.getFormattedPrice());
                o.put("plain", amount + " " + offer.getPriceCurrencyCode());
            }
            if (purchases != null) {
                JSONArray list = new JSONArray();
                for (Purchase p : purchases) {
                    JSONArray ids = new JSONArray();
                    for (Purchase.Product product : p.getProductsList()) {
                        ids.put(product.getProductId());
                    }
                    list.put(new JSONObject()
                            .put("ids", ids)
                            .put("paid", p.getPurchaseState() == Purchase.PurchaseState.PURCHASED)
                            .put("acknowledged", p.isAcknowledged())
                            .put("token", p.getPurchaseToken()));
                }
                o.put("purchases", list);
            }
            said(o.toString());
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
    }
}
