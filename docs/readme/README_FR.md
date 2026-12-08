<div align="center">
  <img src="../../assets/icon/icon-256.png" alt="Fractique" width="128" height="128">
  <h1>Fractique</h1>
  <p><sub>
    <a href="../../README.md">English</a> · <a href="README_UK.md">Українська</a> · <a href="README_RU.md">Русский</a> · <a href="README_DE.md">Deutsch</a> · <strong>Français</strong> · <a href="README_ES.md">Español</a> · <a href="README_IT.md">Italiano</a> · <a href="README_JA.md">日本語</a><br>
    <a href="README_CN.md">简体中文</a> · <a href="README_PT.md">Português</a> · <a href="README_KO.md">한국어</a> · <a href="README_HI.md">हिन्दी</a> · <a href="README_TR.md">Türkçe</a> · <a href="README_PL.md">Polski</a> · <a href="README_ID.md">Bahasa Indonesia</a>
  </sub></p>
  <p>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="https://img.shields.io/github/v/release/tarpetos/fractique?label=version&color=e8743b" alt="Dernière version"></a>
    <a href="https://github.com/tarpetos/fractique/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/tarpetos/fractique/ci-master.yml?branch=master&label=CI&logo=github" alt="CI"></a>
    <a href="https://github.com/tarpetos/fractique/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Ftarpetos.github.io%2Ffractique%2Fdownloads.json&label=t%C3%A9l%C3%A9chargements" alt="Téléchargements"></a>
    <a href="https://github.com/sponsors/tarpetos"><img src="https://img.shields.io/github/sponsors/tarpetos?label=sponsor&logo=githubsponsors&color=ea4aaa" alt="Sponsor"></a>
    <a href="https://hevlich.com/fractique/"><img src="https://img.shields.io/static/v1?label=site%20web&message=hevlich.com%2Ffractique&color=5faaf0" alt="site web: hevlich.com/fractique"></a>
  </p>
  <p>
    <a href="https://apps.apple.com/app/fractique/id6836122841"><img src="../../assets/badges/app-store-fr-fr.svg" alt="Télécharger dans l'App Store" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/windows-fr-fr.svg" alt="Télécharger pour Windows" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/macos-fr-fr.svg" alt="Télécharger pour macOS" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/linux-fr-fr.svg" alt="Télécharger pour Linux" height="48"></a>
    <a href="https://github.com/tarpetos/fractique/releases/latest"><img src="../../assets/badges/android-fr-fr.svg" alt="Télécharger pour Android" height="48"></a>
  </p>
  <p><strong>Un générateur de flammes fractales, de fractales classiques et de fonds d’écran qui donne la même image à partir de la même entrée, sur toutes les plateformes.</strong></p>
</div>

<p align="center">
  <a href="https://www.youtube.com/watch?v=z7EAQGUys8U"><img src="../samples/video.webp" alt="Fractique : des fonds d'écran fractals pour tous les écrans" width="880"></a>
</p>

Fractique crée trois sortes d’images. Des flammes fractales : ces fractales lumineuses et vaporeuses faites de courbes fines et de lumière douce. Des fractales classiques de 24 sortes : de l’ensemble de Mandelbrot, des ensembles de Julia et des attracteurs étranges au Mandelbulb en trois dimensions. Et des fonds d’écran : des feuilles plates aux bords éclairés et aux ombres douces, chacun en version claire et en version sombre. Vous choisissez un préréglage, tirez une image au hasard ou superposez plusieurs flammes, puis vous exportez le résultat à n’importe quelle taille, de l’écran d’un téléphone à un moniteur 4K. Une scène est un seul petit fichier, et le même fichier donne toujours exactement les mêmes pixels, sous Windows, macOS, Linux, Android et iOS.

<p align="center">
  <img src="../samples/aurora-spiral.png" alt="Le préréglage Spirale aurorale : des volutes en spirale turquoise et vertes sur fond sombre" width="880">
</p>

## Ce que fait Fractique

- **Flammes :** 49 variations, des calques avec modes de fusion, symétrie de rotation et en miroir, estimation de densité, lueur, et 30 préréglages intégrés.
- **Fractales :** 20 sortes dans le plan : à temps d’échappement (Mandelbrot, Julia, Burning Ship, Tricorn, Multibrot, Phénix, Magnet), à recherche de racines (Newton, Nova), orbites dessinées comme des densités (Buddhabrot, Clifford, De Jong, Lorenz, Gumowski-Mira, Hopalong, Ikeda) et géométriques (Baderne d’Apollonius, Groupe kleinien, L-système, Liapounov), chacune avec ses préréglages et une image pour chaque graine ; elles partagent les palettes, les calques et le zoom profond des flammes.
- **Solides :** le Mandelbulb, la Mandelbox et l’éponge de Menger en trois dimensions, avec lumière, ombres et brouillard ; tournez autour ou entrez à l’intérieur.
- **Fonds d’écran :** un pour chaque graine, parmi 23 dispositions et 11 matières, chacun en version claire et en version sombre, disposé pour la taille de l’écran.
- **L’application :** une seule base de code pour Windows, macOS, Linux, Android, iOS et le web. L’image remplit la fenêtre et des panneaux de verre flottent au-dessus ; sur ordinateur, l’application a sa propre barre de titre en verre. Trois onglets, « Flammes », « Fractales » et « Formes » (les fonds d’écran), gardent chacun son image et ses images récentes. En 15 langues.
- **Accélération GPU :** là où la carte graphique est nettement plus rapide que le processeur, elle dessine elle-même les flammes, trois attracteurs, les fractales à temps d’échappement et à recherche de racines et les fonds d’écran, et le processeur reste libre. Les exports aux trois niveaux de qualité supérieurs sont toujours rendus par le processeur, exactement.
- **« Aléatoire » et « Muter » :** chaque graine est une image ; les flammes qui ne seraient qu’un point ou un carré plein sont écartées. « Muter » crée une variante de celle qui vous plaît.
- **Calques :** ajoutez une flamme tirée des préréglages ou au hasard, supprimez-la, changez l’ordre, et réglez pour chacune la fusion (« Somme », « Écran », « Dessus ») et l’opacité. Jusqu’à 16 calques. Chaque calque a ses propres couleurs. Outre les palettes, vos propres couleurs : un dégradé d’une à huit, choisies à la main, pour un calque ou un fond d’écran.
- **Taille de l’image :** celle de la fenêtre, l’un des 61 écrans (ordinateurs jusqu’à la 16K, téléphones et tablettes Android, iPhone, iPad, Mac et Apple Watch), ou toute largeur et hauteur de 16 à 16384 pixels.
- **Zoom profond :** le glisser, la molette et le pincement déplacent la vue et l’agrandissent tant qu’elle reste une image : une flamme de 10 à 300 fois, un attracteur de 10 à 100 fois, un fond d’écran 8 fois et les autres fractales jusqu’à dix milliards de fois. L’image suit aussitôt et est redessinée nette dès que la vue s’immobilise.
- **Téléphones :** un écran à part. Un bouton rond crée une nouvelle image, un balayage passe au fond d’écran suivant, une feuille de petites images vivantes choisit le style, et les images que vous gardez forment une collection. Toutes les sortes de fractales y figurent aussi.
- **Export :** un PNG de n’importe quelle taille : tout de suite, tel qu’il est à l’écran, ou rendu en arrière-plan en trois niveaux de qualité supérieurs. Sur un téléphone, il est enregistré dans Photos ou dans la galerie, ou partagé. Toutes les fonctions sont gratuites sur toutes les plateformes ; seule la version de l’App Store (iPhone, iPad, Mac) exporte gratuitement trois images par jour et demande un achat unique, Fractique Pro, pour davantage ou pour une taille personnalisée.
- **Fichiers de projet :** un fichier `.frcq` garde la scène avec sa vue, son ton et sa taille, si bien qu’elle s’ouvre telle qu’elle a été enregistrée ([docs/scene-format.md](../scene-format.md)). Les scènes `.json` simples et les fichiers `.flame` de flam3 et d’Apophysis s’ouvrent aussi. D’un lancement à l’autre, l’application retrouve la session où elle a été quittée.
- **Mises à jour :** une fenêtre liste chaque version publiée avec ses notes et installe n’importe laquelle. Sous Windows, l’application est un seul `.exe` portable qui se remplace lui-même.
- **Répétabilité exacte :** la même scène donne les mêmes pixels sur toutes les machines, ce que vérifient des tests sous Linux, Windows et macOS ([docs/determinism.md](../determinism.md)).
- **L’outil en ligne de commande** (`fractique`) : fait le rendu des flammes, des fractales et des fonds d’écran en PNG, crée des scènes aléatoires et des variantes, convertit les fichiers `.flame` et `.frcq`.
- **Serveur MCP** (`fractique-mcp`, ou `fractique mcp`) : un agent d’IA crée et modifie des scènes, et en fait le rendu ([docs/mcp.md](../mcp.md)).
- **Serveur HTTP** (`fractique-server`) : une API HTTP avec une file d’attente de rendus et des limites, sa référence interactive sur `/docs`, MCP pour les agents d’IA sur `/mcp`, sert l’application web, un téléchargement à part dans chaque version, et un `Dockerfile` pour construire une image ([docs/server.md](../server.md)).

| | |
| --- | --- |
| ![emerald-star](../samples/emerald-star.png) | ![ember-vortex](../samples/ember-vortex.png) |
| Étoile émeraude (deux calques) | Tourbillon de braise |
| ![golden-bloom](../samples/golden-bloom.png) | ![solar-mandala](../samples/solar-mandala.png) |
| Floraison dorée | Mandala solaire |

Cent autres flammes, ainsi que des fractales et des fonds d’écran, chaque image avec le fichier `.frcq` qui la restitue à n’importe quelle taille : [la galerie](../gallery/README.md).

Des fractales d’autres sortes : l’ensemble de Mandelbrot, un ensemble de Julia et l’attracteur de Clifford :

| | | |
| --- | --- | --- |
| ![mandelbrot](../samples/fractal-mandelbrot.png) | ![julia](../samples/fractal-julia.png) | ![clifford](../samples/fractal-clifford.png) |
| Mandelbrot: Spirale | Julia: Spirales | Clifford: Ailes |

D’autres fractales à temps d’échappement et celles à recherche de racines : Burning Ship, Tricorn, Multibrot, Phénix, Magnet, Newton, Nova :

| | | | |
| --- | --- | --- | --- |
| ![burning_ship](../samples/fractal-burning_ship.png) | ![tricorn](../samples/fractal-tricorn.png) | ![multibrot](../samples/fractal-multibrot.png) | ![phoenix](../samples/fractal-phoenix.png) |
| Burning Ship: Navire | Tricorn: Île | Multibrot: Spirales | Phénix: Galaxie |
| ![magnet](../samples/fractal-magnet.png) | ![newton](../samples/fractal-newton.png) | ![nova](../samples/fractal-nova.png) | |
| Magnet: Perles | Newton: Sept | Nova: Étoile | |

Des orbites dessinées comme des densités : le Buddhabrot et les attracteurs de De Jong, de Lorenz, de Gumowski-Mira et Hopalong :

| | | |
| --- | --- | --- |
| ![buddhabrot](../samples/fractal-buddhabrot.png) | ![de_jong](../samples/fractal-de_jong.png) | ![lorenz](../samples/fractal-lorenz.png) |
| Buddhabrot: Nébuleuse | De Jong: Classique | Lorenz: Papillon |
| ![gumowski_mira](../samples/fractal-gumowski_mira.png) | ![hopalong](../samples/fractal-hopalong.png) | |
| Gumowski-Mira: Plumes | Hopalong: Toile | |

Des fractales géométriques : une baderne d’Apollonius, l’ensemble limite d’un groupe kleinien, un L-système et une fractale de Liapounov :

| | | | |
| --- | --- | --- | --- |
| ![apollonian](../samples/fractal-apollonian.png) | ![kleinian](../samples/fractal-kleinian.png) | ![l-system](../samples/fractal-l_system.png) | ![lyapunov](../samples/fractal-lyapunov.png) |
| Baderne d’Apollonius: Triple | Groupe kleinien: Pointe | L-système: Plante | Liapounov: Plumes |

Des solides en trois dimensions : le Mandelbulb, la Mandelbox et l’éponge de Menger :

| | | |
| --- | --- | --- |
| ![mandelbulb](../samples/fractal-mandelbulb.png) | ![mandelbox](../samples/fractal-mandelbox.png) | ![menger sponge](../samples/fractal-menger-sponge.png) |
| Mandelbulb: Couronne | Mandelbox: Station | Éponge de Menger: Classique |

Des fonds d’écran, clairs et sombres, chacun avec sa disposition et sa matière :

| | | | |
| --- | --- | --- | --- |
| ![waves](../samples/wallpaper-waves-light.png) | ![burst](../samples/wallpaper-burst-light.png) | ![tiles](../samples/wallpaper-tiles-light.png) | ![fan](../samples/wallpaper-fan-light.png) |
| Vagues, Verre | Fleur, Lueur | Carreaux, Relief | Éventail, Verre |
| ![discs](../samples/wallpaper-discs-dark.png) | ![bars](../samples/wallpaper-bars-dark.png) | ![arcs](../samples/wallpaper-arcs-dark.png) | ![lines](../samples/wallpaper-lines-dark.png) |
| Disques, Papier | Barres, Papier | Arcs, Carbone | Lignes, Papier |

## Démarrage rapide

Une seule commande compile l’application et l’outil en ligne de commande. Elle installe Rust s’il est absent.

| Système | Commande |
| --- | --- |
| Linux, macOS | `./setup.sh` |
| Windows | `setup.cmd` |

Lancez l’application :

```sh
./target/release/fractique-gui
```

Ou faites un rendu en ligne de commande :

```sh
# un préréglage en image 4K
./target/release/fractique render --preset aurora-spiral --size 3840x2160 --quality high -o aurora.png

# la flamme aléatoire de graine 42, pour un écran de téléphone
./target/release/fractique render --random 42 --size 1080x2400 --quality mobile -o phone.png

# la vue aléatoire de l’ensemble de Mandelbrot de graine 7
./target/release/fractique render --random 7 --fractal mandelbrot --size 1920x1080 -o mandelbrot.png

# le fond d’écran de graine 7 pour un téléphone, clair et sombre
./target/release/fractique render --wallpaper 7 --size 1290x2796 -o wallpaper.png
./target/release/fractique render --wallpaper 7 --dark --size 1290x2796 -o wallpaper-dark.png

# garder une scène aléatoire dans un fichier, la modifier, en faire le rendu
./target/release/fractique randomize 42 -o scene.json
./target/release/fractique render scene.json -o mine.png
```

Sous Windows, les programmes sont `target\release\fractique-gui.exe` et `target\release\fractique.exe`. Tout ce que font l’application et les commandes : [docs/usage.md](../usage.md).

## Testé sur

| Appareil | Système | Processeur | Carte graphique |
| --- | --- | --- | --- |
| PC | Windows 11 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Ubuntu 24.04 (WSL2) | AMD Ryzen 7 5700X | Aucune : le processeur seul |
| PC | Ubuntu 26.04 | AMD Ryzen 7 5700X | NVIDIA GeForce RTX 4070 |
| PC | Arch Linux (Linux 7.3.4) | AMD Ryzen 7 9800X3D | AMD Radeon RX 9070 XT |
| Ordinateur portable, ASUS TUF Gaming FX505DT | Windows 11 | AMD Ryzen 5 3550H | NVIDIA GeForce GTX 1650 |
| Ordinateur portable, HP 15-db1xxx | Debian 13 | AMD Ryzen 3 3200U | AMD Radeon Vega 3 |
| MacBook Pro | macOS 27 | Apple M5 Pro | Apple M5 Pro |
| ZTE Blade A7 | Android 9 | MediaTek Helio P22 | PowerVR GE8320 |
| Asus Zenfone 10 | Android 15 | Qualcomm Snapdragon 8 Gen 2 | Adreno 740 |
| iPhone 13 Pro | iOS 27 | Apple A15 Bionic | Apple A15 |
| iPhone 18 Pro Max | iOS 27 | Apple A20 Pro | Apple A20 Pro |

## Documentation

La documentation est en anglais.

| | |
| --- | --- |
| [docs/usage.md](../usage.md) | L’application, les commandes, les niveaux de qualité, comment modifier une scène |
| [docs/scene-format.md](../scene-format.md) | Chaque champ d’un fichier de scène, chaque variation, les feuilles, le fichier `.frcq` |
| [docs/mcp.md](../mcp.md) | Le serveur MCP : connecter un agent d’IA, les outils |
| [docs/server.md](../server.md) | Le serveur HTTP : points d’accès, limites, Docker |
| [docs/ios.md](../ios.md) | Compiler et lancer sur un iPhone ou dans le simulateur iOS |
| [docs/releasing.md](../releasing.md) | Comment une version est publiée et comment l’application se met à jour |
| [docs/architecture.md](../architecture.md) | Comment les parties s’assemblent, comment fonctionne un rendu |
| [docs/determinism.md](../determinism.md) | Pourquoi un rendu se répète exactement, ce qui est promis et ce qui ne l’est pas |
| [docs/performance.md](../performance.md) | Temps de rendu et mémoire mesurés |
| [docs/roadmap.md](../roadmap.md) | Ce qui est fait et ce qui vient ensuite |

## Licence

[PolyForm Noncommercial License 1.0.0](../../LICENSE.md) : gratuit pour tout usage non commercial. Pour un usage commercial, demandez une licence distincte à l’auteur. Les licences tierces sont listées dans [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Contributions : voir [CONTRIBUTING.md](../../CONTRIBUTING.md).
