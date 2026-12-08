<div align="center">
  <img src="../../assets/icon/icon-256.png" alt="Fractique" width="128" height="128">
  <h1>Fractique</h1>
  <p><sub>
    <a href="../../README.md">English</a> · <a href="README_UK.md">Українська</a> · <a href="README_RU.md">Русский</a> · <a href="README_DE.md">Deutsch</a> · <a href="README_FR.md">Français</a> · <a href="README_ES.md">Español</a> · <a href="README_IT.md">Italiano</a> · <a href="README_JA.md">日本語</a><br>
    <a href="README_CN.md">简体中文</a> · <a href="README_PT.md">Português</a> · <a href="README_KO.md">한국어</a> · <a href="README_HI.md">हिन्दी</a> · <strong>Türkçe</strong> · <a href="README_PL.md">Polski</a> · <a href="README_ID.md">Bahasa Indonesia</a>
  </sub></p>
  <p>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="https://img.shields.io/github/v/release/tarpetos/fractique?label=s%C3%BCr%C3%BCm&color=e8743b" alt="Son sürüm"></a>
    <a href="https://github.com/tarpetos/fractique/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/tarpetos/fractique/ci-master.yml?branch=master&label=CI&logo=github" alt="CI"></a>
    <a href="https://github.com/tarpetos/fractique/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Ftarpetos.github.io%2Ffractique%2Fdownloads.json&label=indirme" alt="İndirme"></a>
    <a href="https://github.com/sponsors/tarpetos"><img src="https://img.shields.io/github/sponsors/tarpetos?label=sponsor&logo=githubsponsors&color=ea4aaa" alt="Sponsor"></a>
    <a href="https://hevlich.com/fractique/"><img src="https://img.shields.io/static/v1?label=web%20sitesi&message=hevlich.com%2Ffractique&color=5faaf0" alt="web sitesi: hevlich.com/fractique"></a>
  </p>
  <p>
    <a href="https://apps.apple.com/app/fractique/id6836122841"><img src="../../assets/badges/app-store-tr-tr.svg" alt="App Store'dan İndirin" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/windows-tr-tr.svg" alt="Windows için indir" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/macos-tr-tr.svg" alt="macOS için indir" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/linux-tr-tr.svg" alt="Linux için indir" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/android-tr-tr.svg" alt="Android için indir" height="48"></a>
  </p>
  <p><strong>Aynı girdiden her platformda aynı görüntüyü üreten bir fraktal alev, klasik fraktal ve duvar kâğıdı üreteci.</strong></p>
</div>

<p align="center">
  <a href="https://www.youtube.com/watch?v=z7EAQGUys8U"><img src="../samples/video.webp" alt="Fractique: her ekran için fraktal duvar kağıtları" width="880"></a>
</p>

Fractique üç tür görüntü üretir. Fraktal alevler: ince eğrilerden ve yumuşak ışıktan oluşan, parlayan, tül gibi fraktallar. 24 türde klasik fraktal: Mandelbrot kümesi, Julia kümeleri ve garip çekicilerden üç boyutlu Mandelbulb’a kadar. Ve duvar kâğıtları: kenarları aydınlatılmış, yumuşak gölgeli düz levhalar; her birinin açık ve koyu sürümü vardır. Bir hazır ayar seçer, rastgele bir görüntü üretir ya da birkaç alevi üst üste bindirirsiniz ve sonucu telefon ekranından 4K monitöre kadar istediğiniz boyutta dışa aktarırsınız. Bir sahne tek bir küçük dosyadır ve aynı dosya Windows, macOS, Linux, Android ve iOS’ta her zaman tam olarak aynı pikselleri verir.

<p align="center">
  <img src="../samples/aurora-spiral.png" alt="Aurora Sarmalı hazır ayarı: koyu bir arka planda turkuaz ve yeşil sarmal tüller" width="880">
</p>

## Fractique neler yapar

- **Alevler:** 49 varyasyon, karıştırma modlu katmanlar, dönme ve ayna simetrisi, yoğunluk kestirimi, ışıltı ve 30 yerleşik hazır ayar.
- **Fraktallar:** düzlemde 20 tür: kaçış zamanı (Mandelbrot, Julia, Burning Ship, Tricorn, Multibrot, Anka, Magnet), kök bulma (Newton, Nova), yoğunluk olarak çizilen yörüngeler (Buddhabrot, Clifford, De Jong, Lorenz, Gumowski-Mira, Hopalong, Ikeda) ve geometrik (Apollonius contası, Klein grubu, L-sistemi, Lyapunov); her birinin hazır ayarları ve her tohum için bir görüntüsü vardır. Paletleri, katmanları ve derin yakınlaştırmayı alevlerle paylaşırlar.
- **Katı cisimler:** üç boyutta Mandelbulb, Mandelbox ve Menger süngeri; ışık, gölge ve sisle. Çevrelerinde dönebilir ya da içlerine girebilirsiniz.
- **Duvar kâğıtları:** her tohum için bir tane; 23 düzen ve 11 malzemeden, her biri açık ve koyu sürümüyle, ekranın boyutuna göre yerleştirilir.
- **Uygulama:** Windows, macOS, Linux, Android, iOS ve web için tek kod tabanı. Görüntü pencereyi doldurur, üzerinde cam paneller süzülür; masaüstünde uygulamanın kendi cam başlık çubuğu vardır. Üç sekme, “Alevler”, “Fraktallar” ve “Şekiller” (duvar kâğıtları), her biri kendi görüntüsünü ve son görüntülerini saklar. 15 dilde.
- **GPU hızlandırma:** ekran kartının işlemciden belirgin biçimde hızlı olduğu yerde alevleri, üç çekiciyi, kaçış zamanı ile kök bulma fraktallarını ve duvar kâğıtlarını ekran kartı kendisi çizer, işlemci boşta kalır. Üç yüksek kalite düzeyindeki dışa aktarımları her zaman işlemci, tam olarak işler.
- **“Rastgele” ve “Mutasyon”:** her tohum bir görüntüdür; bir nokta ya da dolu bir kare olacak alevler atlanır. “Mutasyon”, beğendiğinizin bir varyantını üretir.
- **Katmanlar:** hazır ayarlardan ya da rastgele bir alev ekleyin, kaldırın, sırasını değiştirin ve her birinin karıştırmasını (“Ekle”, “Ekran”, “Üstüne”) ve opaklığını ayarlayın. En çok 16 katman. Her katmanın kendi renkleri vardır. Paletlerin yanında kendi renkleriniz: elle seçilmiş birden sekize kadar renkten bir geçiş, bir katman ya da duvar kâğıdı için.
- **Görüntü boyutu:** pencerenin kendi boyutu, 61 ekrandan biri (16K’ya kadar bilgisayarlar, Android telefon ve tabletler, iPhone, iPad, Mac ve Apple Watch’lar) ya da 16 ile 16384 piksel arasında herhangi bir genişlik ve yükseklik.
- **Derin yakınlaştırma:** sürükleme, tekerlek ve kıstırma hareketi görünümü kaydırır ve resim olarak kaldığı sürece büyütür: bir alevi 10 ila 300 kat, bir çekiciyi 10 ila 100 kat, bir duvar kâğıdını 8 kat, diğer fraktalları on milyar kata kadar. Görüntü hemen izler, görünüm durduğunda da net olarak yeniden çizilir.
- **Telefonlar:** kendine ait bir ekran. Yuvarlak bir düğme yeni bir görüntü üretir, bir kaydırma sonraki duvar kâğıdına geçer, küçük canlı görüntülerden oluşan bir sayfa stili seçtirir ve sakladığınız görüntüler bir koleksiyon oluşturur. Tüm fraktal türleri de oradadır.
- **Dışa aktarma:** istediğiniz boyutta bir PNG: ekrandaki haliyle anında ya da üç daha yüksek kalite düzeyinde arka planda işlenerek. Telefonda Fotoğraflar’a ya da galeriye kaydedilir veya paylaşılır. Tüm özellikler her platformda ücretsizdir; yalnızca App Store sürümü (iPhone, iPad, Mac) günde üç resmi ücretsiz dışa aktarır; daha fazlası ya da özel bir boyut için tek seferlik Fractique Pro satın alımı gerekir.
- **Proje dosyaları:** `.frcq` dosyası sahneyi görünümü, tonu ve boyutuyla birlikte saklar; böylece kaydedildiği gibi açılır ([docs/scene-format.md](../scene-format.md)). Düz `.json` sahneleri ile flam3 ve Apophysis’in `.flame` dosyaları da açılır. Uygulama, açılışlar arasında bırakıldığı oturuma geri döner.
- **Güncellemeler:** bir pencere yayımlanan her sürümü notlarıyla listeler ve istediğinizi kurar. Windows’ta uygulama, kendi kendini değiştiren tek bir taşınabilir `.exe` dosyasıdır.
- **Tam yinelenebilirlik:** aynı sahne her makinede aynı pikselleri verir; bunu Linux, Windows ve macOS’taki testler doğrular ([docs/determinism.md](../determinism.md)).
- **Komut satırı aracı** (`fractique`): alevleri, fraktalları ve duvar kâğıtlarını PNG olarak işler, rastgele sahneler ve varyantlar üretir, `.flame` ve `.frcq` dosyalarını dönüştürür.
- **MCP sunucusu** (`fractique-mcp` ya da `fractique mcp`): bir yapay zekâ ajanı sahneler oluşturur, değiştirir ve işler ([docs/mcp.md](../mcp.md)).
- **HTTP sunucusu** (`fractique-server`): işleme kuyruğu ve sınırları olan bir HTTP API’si; `/docs` adresinde etkileşimli başvuru sayfası; `/mcp` adresinde yapay zekâ ajanları için MCP; web uygulamasını sunar, her sürümde ayrı bir indirme ve imaj oluşturmak için bir `Dockerfile` ([docs/server.md](../server.md)).

| | |
| --- | --- |
| ![emerald-star](../samples/emerald-star.png) | ![ember-vortex](../samples/ember-vortex.png) |
| Zümrüt Yıldız (iki katman) | Kor Girdabı |
| ![golden-bloom](../samples/golden-bloom.png) | ![solar-mandala](../samples/solar-mandala.png) |
| Altın Çiçek | Güneş Mandalası |

Yüz alev daha, ayrıca fraktallar ve duvar kâğıtları; her görsel, onu istenen boyutta yeniden oluşturan `.frcq` dosyasıyla: [galeri](../gallery/README.md).

Başka türden fraktallar: Mandelbrot kümesi, bir Julia kümesi ve Clifford çekicisi:

| | | |
| --- | --- | --- |
| ![mandelbrot](../samples/fractal-mandelbrot.png) | ![julia](../samples/fractal-julia.png) | ![clifford](../samples/fractal-clifford.png) |
| Mandelbrot: Sarmal | Julia: Sarmallar | Clifford: Kanatlar |

Diğer kaçış zamanı fraktalları ve kök bulma fraktalları: Burning Ship, Tricorn, Multibrot, Anka, Magnet, Newton, Nova:

| | | | |
| --- | --- | --- | --- |
| ![burning_ship](../samples/fractal-burning_ship.png) | ![tricorn](../samples/fractal-tricorn.png) | ![multibrot](../samples/fractal-multibrot.png) | ![phoenix](../samples/fractal-phoenix.png) |
| Burning Ship: Gemi | Tricorn: Ada | Multibrot: Sarmallar | Anka: Galaksi |
| ![magnet](../samples/fractal-magnet.png) | ![newton](../samples/fractal-newton.png) | ![nova](../samples/fractal-nova.png) | |
| Magnet: İnciler | Newton: Yedi | Nova: Yıldız | |

Yoğunluk olarak çizilen yörüngeler: Buddhabrot ile De Jong, Lorenz, Gumowski-Mira ve Hopalong çekicileri:

| | | |
| --- | --- | --- |
| ![buddhabrot](../samples/fractal-buddhabrot.png) | ![de_jong](../samples/fractal-de_jong.png) | ![lorenz](../samples/fractal-lorenz.png) |
| Buddhabrot: Bulutsu | De Jong: Klasik | Lorenz: Kelebek |
| ![gumowski_mira](../samples/fractal-gumowski_mira.png) | ![hopalong](../samples/fractal-hopalong.png) | |
| Gumowski-Mira: Tüyler | Hopalong: Örümcek Ağı | |

Geometrik fraktallar: bir Apollonius contası, bir Klein grubunun limit kümesi, bir L-sistemi ve bir Lyapunov fraktalı:

| | | | |
| --- | --- | --- | --- |
| ![apollonian](../samples/fractal-apollonian.png) | ![kleinian](../samples/fractal-kleinian.png) | ![l-system](../samples/fractal-l_system.png) | ![lyapunov](../samples/fractal-lyapunov.png) |
| Apollonius contası: Üçlü | Klein grubu: Sivri Uç | L-sistemi: Bitki | Lyapunov: Tüyler |

Üç boyutlu katı cisimler: Mandelbulb, Mandelbox ve Menger süngeri:

| | | |
| --- | --- | --- |
| ![mandelbulb](../samples/fractal-mandelbulb.png) | ![mandelbox](../samples/fractal-mandelbox.png) | ![menger sponge](../samples/fractal-menger-sponge.png) |
| Mandelbulb: Taç | Mandelbox: İstasyon | Menger süngeri: Klasik |

Açık ve koyu duvar kâğıtları, her biri kendi düzeni ve malzemesiyle:

| | | | |
| --- | --- | --- | --- |
| ![waves](../samples/wallpaper-waves-light.png) | ![burst](../samples/wallpaper-burst-light.png) | ![tiles](../samples/wallpaper-tiles-light.png) | ![fan](../samples/wallpaper-fan-light.png) |
| Dalgalar, Cam | Çiçek, Parıltı | Karolar, Kabartma | Yelpaze, Cam |
| ![discs](../samples/wallpaper-discs-dark.png) | ![bars](../samples/wallpaper-bars-dark.png) | ![arcs](../samples/wallpaper-arcs-dark.png) | ![lines](../samples/wallpaper-lines-dark.png) |
| Diskler, Kâğıt | Çubuklar, Kâğıt | Yaylar, Karbon | Çizgiler, Kâğıt |

## Hızlı başlangıç

Tek bir komut uygulamayı ve komut satırı aracını derler. Rust yoksa onu da kurar.

| Sistem | Komut |
| --- | --- |
| Linux, macOS | `./setup.sh` |
| Windows | `setup.cmd` |

Uygulamayı başlatın:

```sh
./target/release/fractique-gui
```

Ya da komut satırından işleyin:

```sh
# 4K görüntü olarak bir hazır ayar
./target/release/fractique render --preset aurora-spiral --size 3840x2160 --quality high -o aurora.png

# telefon ekranı için 42 tohumunun rastgele alevi
./target/release/fractique render --random 42 --size 1080x2400 --quality mobile -o phone.png

# 7 tohumunun rastgele Mandelbrot görünümü
./target/release/fractique render --random 7 --fractal mandelbrot --size 1920x1080 -o mandelbrot.png

# telefon için 7 tohumunun duvar kâğıdı, açık ve koyu
./target/release/fractique render --wallpaper 7 --size 1290x2796 -o wallpaper.png
./target/release/fractique render --wallpaper 7 --dark --size 1290x2796 -o wallpaper-dark.png

# rastgele bir sahneyi dosya olarak saklayın, değiştirin, işleyin
./target/release/fractique randomize 42 -o scene.json
./target/release/fractique render scene.json -o mine.png
```

Windows’ta programlar `target\release\fractique-gui.exe` ve `target\release\fractique.exe` konumundadır. Uygulamanın ve komutların yaptığı her şey: [docs/usage.md](../usage.md).

## Test edilen cihazlar

| Cihaz | Sistem | İşlemci | Grafik |
| --- | --- | --- | --- |
| PC | Windows 11 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Ubuntu 24.04 (WSL2) | AMD Ryzen 7 5700X | Yok: yalnızca işlemci |
| PC | Ubuntu 26.04 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Arch Linux (Linux 7.3.4) | AMD Ryzen 7 9800X3D | AMD Radeon RX 9070 XT |
| Dizüstü bilgisayar, ASUS TUF Gaming FX505DT | Windows 11 | AMD Ryzen 5 3550H | NVIDIA GeForce GTX 1650 |
| Dizüstü bilgisayar, HP 15-db1xxx | Debian 13 | AMD Ryzen 3 3200U | AMD Radeon Vega 3 |
| MacBook Pro | macOS 27 | Apple M5 Pro | Apple M5 Pro |
| ZTE Blade A7 | Android 9 | MediaTek Helio P22 | PowerVR GE8320 |
| Asus Zenfone 10 | Android 15 | Qualcomm Snapdragon 8 Gen 2 | Adreno 740 |
| iPhone 13 Pro | iOS 27 | Apple A15 Bionic | Apple A15 |
| iPhone 18 Pro Max | iOS 27 | Apple A20 Pro | Apple A20 Pro |

## Belgeler

Belgeler İngilizcedir.

| | |
| --- | --- |
| [docs/usage.md](../usage.md) | Uygulama, komutlar, kalite düzeyleri, bir sahnenin nasıl düzenleneceği |
| [docs/scene-format.md](../scene-format.md) | Sahne dosyasının her alanı, her varyasyon, levhalar, `.frcq` dosyası |
| [docs/mcp.md](../mcp.md) | MCP sunucusu: bir yapay zekâ ajanını bağlama, araçlar |
| [docs/server.md](../server.md) | HTTP sunucusu: uç noktalar, sınırlar, Docker |
| [docs/ios.md](../ios.md) | iPhone’da ya da iOS Simülatörü’nde derleme ve çalıştırma |
| [docs/releasing.md](../releasing.md) | Bir sürümün nasıl yayımlandığı, uygulamanın kendini nasıl güncellediği |
| [docs/architecture.md](../architecture.md) | Parçaların nasıl bir araya geldiği, bir işlemenin nasıl çalıştığı |
| [docs/determinism.md](../determinism.md) | Bir işlemenin neden tam olarak yinelendiği, neyin vaat edilip neyin edilmediği |
| [docs/performance.md](../performance.md) | Ölçülen işleme süreleri ve bellek |
| [docs/roadmap.md](../roadmap.md) | Neler yapıldı, sırada neler var |

## Lisans

[PolyForm Noncommercial License 1.0.0](../../LICENSE.md): ticari olmayan her kullanım için ücretsizdir. Ticari kullanım için yazardan ayrı bir lisans isteyin. Üçüncü taraf lisansları [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) dosyasında listelenmiştir. Katkılar: bkz. [CONTRIBUTING.md](../../CONTRIBUTING.md).
