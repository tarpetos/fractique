<div align="center">
  <img src="../../assets/icon/icon-256.png" alt="Fractique" width="128" height="128">
  <h1>Fractique</h1>
  <p><sub>
    <a href="../../README.md">English</a> · <a href="README_UK.md">Українська</a> · <a href="README_RU.md">Русский</a> · <a href="README_DE.md">Deutsch</a> · <a href="README_FR.md">Français</a> · <a href="README_ES.md">Español</a> · <a href="README_IT.md">Italiano</a> · <a href="README_JA.md">日本語</a><br>
    <a href="README_CN.md">简体中文</a> · <a href="README_PT.md">Português</a> · <a href="README_KO.md">한국어</a> · <a href="README_HI.md">हिन्दी</a> · <a href="README_TR.md">Türkçe</a> · <strong>Polski</strong> · <a href="README_ID.md">Bahasa Indonesia</a>
  </sub></p>
  <p>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="https://img.shields.io/github/v/release/tarpetos/fractique?label=wydanie&color=e8743b" alt="Najnowsze wydanie"></a>
    <a href="https://github.com/tarpetos/fractique/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/tarpetos/fractique/ci-master.yml?branch=master&label=CI&logo=github" alt="CI"></a>
    <a href="https://github.com/tarpetos/fractique/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Ftarpetos.github.io%2Ffractique%2Fdownloads.json&label=pobrania" alt="Pobrania"></a>
    <a href="https://github.com/sponsors/tarpetos"><img src="https://img.shields.io/github/sponsors/tarpetos?label=sponsor&logo=githubsponsors&color=ea4aaa" alt="Sponsor"></a>
    <a href="https://hevlich.com/fractique/"><img src="https://img.shields.io/static/v1?label=strona&message=hevlich.com%2Ffractique&color=5faaf0" alt="strona: hevlich.com/fractique"></a>
  </p>
  <p>
    <a href="https://apps.apple.com/app/fractique/id6836122841"><img src="../../assets/badges/app-store-pl-pl.svg" alt="Pobierz z App Store" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/windows-pl-pl.svg" alt="Pobierz na Windows" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/macos-pl-pl.svg" alt="Pobierz na macOS" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/linux-pl-pl.svg" alt="Pobierz na Linux" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/android-pl-pl.svg" alt="Pobierz na Android" height="48"></a>
  </p>
  <p><strong>Generator fraktalnych płomieni, klasycznych fraktali i tapet, który z tych samych danych wejściowych daje ten sam obraz na każdej platformie.</strong></p>
</div>

<p align="center">
  <a href="https://www.youtube.com/watch?v=z7EAQGUys8U"><img src="../samples/video.webp" alt="Fractique: fraktalne tapety na każdy ekran" width="880"></a>
</p>

Fractique tworzy obrazy trzech rodzajów. Fraktalne płomienie: świetliste, zwiewne fraktale z cienkich krzywych i miękkiego światła. Klasyczne fraktale 24 rodzajów: od zbioru Mandelbrota, zbiorów Julii i dziwnych atraktorów po Mandelbulb w trzech wymiarach. Oraz tapety: płaskie arkusze z podświetlonymi krawędziami i miękkimi cieniami, każda w wersji jasnej i ciemnej. Wybierasz preset, losujesz obraz albo nakładasz na siebie kilka płomieni i eksportujesz wynik w dowolnym rozmiarze, od ekranu telefonu po monitor 4K. Scena to jeden mały plik, a ten sam plik zawsze daje dokładnie te same piksele w systemach Windows, macOS, Linux, Android i iOS.

<p align="center">
  <img src="../samples/aurora-spiral.png" alt="Preset Spirala zorzy: turkusowe i zielone spiralne smugi na ciemnym tle" width="880">
</p>

## Co potrafi Fractique

- **Płomienie:** 49 wariacji, warstwy z trybami mieszania, symetria obrotowa i lustrzana, estymacja gęstości, poświata oraz 30 wbudowanych presetów.
- **Fraktale:** 20 rodzajów na płaszczyźnie: czasu ucieczki (Mandelbrot, Julia, Płonący statek, Tricorn, Multibrot, Feniks, Magnet), szukania pierwiastków (Newton, Nova), orbity rysowane jako gęstości (Buddhabrot, Clifford, De Jong, Lorenz, Gumowski-Mira, Hopalong, Ikeda) i geometryczne (Uszczelka Apoloniusza, Grupa Kleina, L-system, Lapunow), każdy z presetami i obrazem dla każdego ziarna; mają te same palety, warstwy i głębokie powiększenie co płomienie.
- **Bryły:** Mandelbulb, Mandelbox i gąbka Mengera w trzech wymiarach, ze światłem, cieniami i mgłą; można je obejść dookoła albo wejść do środka.
- **Tapety:** osobna dla każdego ziarna, z 23 układów i 11 materiałów, każda w wersji jasnej i ciemnej, rozłożona pod rozmiar ekranu.
- **Aplikacja:** jedna baza kodu dla systemów Windows, macOS, Linux, Android, iOS i dla przeglądarki. Obraz wypełnia okno, a nad nim unoszą się szklane panele; na komputerze aplikacja ma własny szklany pasek tytułu. Trzy karty, „Płomienie”, „Fraktale” i „Kształty” (tapety), zachowują każda swój obraz i swoje ostatnie obrazy. W 15 językach.
- **Akceleracja GPU:** tam, gdzie karta graficzna jest wyraźnie szybsza od procesora, sama rysuje płomienie, trzy atraktory, fraktale czasu ucieczki i szukania pierwiastków oraz tapety, a procesor pozostaje wolny. Eksport na trzech wyższych poziomach jakości zawsze renderuje procesor, dokładnie.
- **„Losuj” i „Mutuj”:** każde ziarno to obraz; płomienie, które byłyby kropką albo wypełnionym kwadratem, są pomijane. „Mutuj” tworzy wariant tego, który ci się podoba.
- **Warstwy:** dodaj płomień z presetów albo losowy, usuń go, zmień kolejność i ustaw dla każdej mieszanie („Suma”, „Ekran”, „Nad”) oraz krycie. Do 16 warstw. Każda warstwa ma własne kolory. Oprócz palet własne kolory: gradient z jednego do ośmiu, wybranych ręcznie, dla warstwy lub tapety.
- **Rozmiar obrazu:** rozmiar samego okna, jeden z 61 ekranów (komputery do 16K, telefony i tablety z Androidem, iPhone’y, iPady, Maki i Apple Watch) albo dowolna szerokość i wysokość od 16 do 16384 pikseli.
- **Głęboki zoom:** przeciąganie, kółko myszy i szczypanie przesuwają widok i powiększają go, dopóki pozostaje obrazem: płomień od 10 do 300 razy, atraktor od 10 do 100 razy, tapetę 8 razy, a pozostałe fraktale do dziesięciu miliardów razy. Obraz podąża od razu, a gdy widok się zatrzyma, jest rysowany na nowo, ostro.
- **Telefony:** własny ekran. Jeden okrągły przycisk tworzy nowy obraz, przesunięcie palcem prowadzi do następnej tapety, arkusz z małymi żywymi obrazkami wybiera styl, a zachowane obrazy tworzą kolekcję. Są tam też wszystkie rodzaje fraktali.
- **Eksport:** PNG w dowolnym rozmiarze: natychmiast, taki jak na ekranie, albo renderowany w tle na trzech wyższych poziomach jakości. Na telefonie trafia do Zdjęć lub galerii albo jest udostępniany. Wszystkie funkcje są darmowe na każdej platformie; tylko wersja z App Store (iPhone, iPad, Mac) eksportuje za darmo trzy obrazy dziennie i wymaga jednorazowego zakupu Fractique Pro, aby eksportować więcej albo we własnym rozmiarze.
- **Pliki projektu:** plik `.frcq` przechowuje scenę razem z widokiem, tonem i rozmiarem, więc otwiera się taka, jaka została zapisana ([docs/scene-format.md](../scene-format.md)). Otwierają się też zwykłe sceny `.json` i pliki `.flame` z flam3 i Apophysis. Między uruchomieniami aplikacja wraca do sesji, w której ją zostawiono.
- **Aktualizacje:** okno pokazuje każdą wydaną wersję z jej opisem i instaluje dowolną z nich. W systemie Windows aplikacja to jeden przenośny plik `.exe`, który sam siebie podmienia.
- **Dokładna powtarzalność:** ta sama scena daje te same piksele na każdej maszynie, co sprawdzają testy w systemach Linux, Windows i macOS ([docs/determinism.md](../determinism.md)).
- **Narzędzie wiersza poleceń** (`fractique`): renderuje płomienie, fraktale i tapety do PNG, tworzy losowe sceny i warianty, konwertuje pliki `.flame` i `.frcq`.
- **Serwer MCP** (`fractique-mcp` albo `fractique mcp`): agent AI tworzy, zmienia i renderuje sceny ([docs/mcp.md](../mcp.md)).
- **Serwer HTTP** (`fractique-server`): API HTTP z kolejką renderowania i limitami, jego interaktywna dokumentacja pod `/docs`, MCP dla agentów AI pod `/mcp`, udostępnia aplikację webową, osobny plik do pobrania w każdym wydaniu oraz `Dockerfile` do zbudowania obrazu ([docs/server.md](../server.md)).

| | |
| --- | --- |
| ![emerald-star](../samples/emerald-star.png) | ![ember-vortex](../samples/ember-vortex.png) |
| Szmaragdowa gwiazda (dwie warstwy) | Żarzący się wir |
| ![golden-bloom](../samples/golden-bloom.png) | ![solar-mandala](../samples/solar-mandala.png) |
| Złoty rozkwit | Słoneczna mandala |

Jeszcze sto płomieni, a także fraktale i tapety, każdy obraz z plikiem `.frcq`, który odtwarza go w dowolnym rozmiarze: [galeria](../gallery/README.md).

Fraktale innych rodzajów: zbiór Mandelbrota, zbiór Julii i atraktor Clifforda:

| | | |
| --- | --- | --- |
| ![mandelbrot](../samples/fractal-mandelbrot.png) | ![julia](../samples/fractal-julia.png) | ![clifford](../samples/fractal-clifford.png) |
| Mandelbrot: Spirala | Julia: Spirale | Clifford: Skrzydła |

Inne fraktale czasu ucieczki oraz fraktale szukania pierwiastków: Płonący statek, Tricorn, Multibrot, Feniks, Magnet, Newton, Nova:

| | | | |
| --- | --- | --- | --- |
| ![burning_ship](../samples/fractal-burning_ship.png) | ![tricorn](../samples/fractal-tricorn.png) | ![multibrot](../samples/fractal-multibrot.png) | ![phoenix](../samples/fractal-phoenix.png) |
| Płonący statek: Statek | Tricorn: Wyspa | Multibrot: Spirale | Feniks: Galaktyka |
| ![magnet](../samples/fractal-magnet.png) | ![newton](../samples/fractal-newton.png) | ![nova](../samples/fractal-nova.png) | |
| Magnet: Perły | Newton: Siedem | Nova: Gwiazda | |

Orbity rysowane jako gęstości: Buddhabrot oraz atraktory De Jonga, Lorenza, Gumowskiego-Miry i Hopalong:

| | | |
| --- | --- | --- |
| ![buddhabrot](../samples/fractal-buddhabrot.png) | ![de_jong](../samples/fractal-de_jong.png) | ![lorenz](../samples/fractal-lorenz.png) |
| Buddhabrot: Mgławica | De Jong: Klasyka | Lorenz: Motyl |
| ![gumowski_mira](../samples/fractal-gumowski_mira.png) | ![hopalong](../samples/fractal-hopalong.png) | |
| Gumowski-Mira: Pióra | Hopalong: Pajęczyna | |

Fraktale geometryczne: uszczelka Apoloniusza, zbiór graniczny grupy Kleina, L-system i fraktal Lapunowa:

| | | | |
| --- | --- | --- | --- |
| ![apollonian](../samples/fractal-apollonian.png) | ![kleinian](../samples/fractal-kleinian.png) | ![l-system](../samples/fractal-l_system.png) | ![lyapunov](../samples/fractal-lyapunov.png) |
| Uszczelka Apoloniusza: Potrójny | Grupa Kleina: Ostrze | L-system: Roślina | Lapunow: Pióra |

Bryły w trzech wymiarach: Mandelbulb, Mandelbox i gąbka Mengera:

| | | |
| --- | --- | --- |
| ![mandelbulb](../samples/fractal-mandelbulb.png) | ![mandelbox](../samples/fractal-mandelbox.png) | ![menger sponge](../samples/fractal-menger-sponge.png) |
| Mandelbulb: Korona | Mandelbox: Stacja | Gąbka Mengera: Klasyczny |

Tapety, jasne i ciemne, każda ze swoim układem i materiałem:

| | | | |
| --- | --- | --- | --- |
| ![waves](../samples/wallpaper-waves-light.png) | ![burst](../samples/wallpaper-burst-light.png) | ![tiles](../samples/wallpaper-tiles-light.png) | ![fan](../samples/wallpaper-fan-light.png) |
| Fale, Szkło | Kwiat, Poświata | Kafle, Relief | Wachlarz, Szkło |
| ![discs](../samples/wallpaper-discs-dark.png) | ![bars](../samples/wallpaper-bars-dark.png) | ![arcs](../samples/wallpaper-arcs-dark.png) | ![lines](../samples/wallpaper-lines-dark.png) |
| Dyski, Papier | Belki, Papier | Łuki, Karbon | Linie, Papier |

## Szybki start

Jedno polecenie buduje aplikację i narzędzie wiersza poleceń. Jeśli brakuje Rusta, instaluje go.

| System | Polecenie |
| --- | --- |
| Linux, macOS | `./setup.sh` |
| Windows | `setup.cmd` |

Uruchom aplikację:

```sh
./target/release/fractique-gui
```

Albo renderuj z wiersza poleceń:

```sh
# preset jako obraz 4K
./target/release/fractique render --preset aurora-spiral --size 3840x2160 --quality high -o aurora.png

# losowy płomień z ziarna 42 na ekran telefonu
./target/release/fractique render --random 42 --size 1080x2400 --quality mobile -o phone.png

# losowy widok zbioru Mandelbrota z ziarna 7
./target/release/fractique render --random 7 --fractal mandelbrot --size 1920x1080 -o mandelbrot.png

# tapeta z ziarna 7 na telefon, jasna i ciemna
./target/release/fractique render --wallpaper 7 --size 1290x2796 -o wallpaper.png
./target/release/fractique render --wallpaper 7 --dark --size 1290x2796 -o wallpaper-dark.png

# zachować losową scenę w pliku, zmienić ją, wyrenderować
./target/release/fractique randomize 42 -o scene.json
./target/release/fractique render scene.json -o mine.png
```

W systemie Windows programy to `target\release\fractique-gui.exe` i `target\release\fractique.exe`. Wszystko, co potrafią aplikacja i polecenia: [docs/usage.md](../usage.md).

## Testowano na

| Urządzenie | System | Procesor | Grafika |
| --- | --- | --- | --- |
| PC | Windows 11 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Ubuntu 24.04 (WSL2) | AMD Ryzen 7 5700X | Brak: tylko procesor |
| PC | Ubuntu 26.04 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Arch Linux (Linux 7.3.4) | AMD Ryzen 7 9800X3D | AMD Radeon RX 9070 XT |
| Laptop, ASUS TUF Gaming FX505DT | Windows 11 | AMD Ryzen 5 3550H | NVIDIA GeForce GTX 1650 |
| Laptop, HP 15-db1xxx | Debian 13 | AMD Ryzen 3 3200U | AMD Radeon Vega 3 |
| MacBook Pro | macOS 27 | Apple M5 Pro | Apple M5 Pro |
| ZTE Blade A7 | Android 9 | MediaTek Helio P22 | PowerVR GE8320 |
| Asus Zenfone 10 | Android 15 | Qualcomm Snapdragon 8 Gen 2 | Adreno 740 |
| iPhone 13 Pro | iOS 27 | Apple A15 Bionic | Apple A15 |
| iPhone 18 Pro Max | iOS 27 | Apple A20 Pro | Apple A20 Pro |

## Dokumentacja

Dokumentacja jest po angielsku.

| | |
| --- | --- |
| [docs/usage.md](../usage.md) | Aplikacja, polecenia, poziomy jakości, jak edytować scenę |
| [docs/scene-format.md](../scene-format.md) | Każde pole pliku sceny, każda wariacja, arkusze, plik `.frcq` |
| [docs/mcp.md](../mcp.md) | Serwer MCP: podłączanie agenta AI, narzędzia |
| [docs/server.md](../server.md) | Serwer HTTP: punkty końcowe, limity, Docker |
| [docs/ios.md](../ios.md) | Budowanie i uruchamianie na iPhonie lub w symulatorze iOS |
| [docs/releasing.md](../releasing.md) | Jak powstaje wydanie i jak aplikacja sama się aktualizuje |
| [docs/architecture.md](../architecture.md) | Jak części do siebie pasują, jak działa renderowanie |
| [docs/determinism.md](../determinism.md) | Dlaczego renderowanie powtarza się dokładnie, co jest obiecane, a co nie |
| [docs/performance.md](../performance.md) | Zmierzone czasy renderowania i zużycie pamięci |
| [docs/roadmap.md](../roadmap.md) | Co jest zrobione i co dalej |

## Licencja

[PolyForm Noncommercial License 1.0.0](../../LICENSE.md): bezpłatna do każdego użytku niekomercyjnego. W sprawie użytku komercyjnego poproś autora o osobną licencję. Licencje stron trzecich są wymienione w [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Wkład w projekt: zobacz [CONTRIBUTING.md](../../CONTRIBUTING.md).
