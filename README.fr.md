<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-fr-dark.jpg">
    <img src="docs/assets/banner-fr-light.jpg" alt="Ignis. Créez votre jeu avec les technologies du web. Publiez-le sous forme de programme autonome.">
  </picture>
</h1>

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh.md) | [हिन्दी](README.hi.md) | [Español](README.es.md) | **Français** | [Deutsch](README.de.md)

Votre agent de code sait déjà écrire un jeu entier en JavaScript. Ignis transforme le dossier du jeu en programme pour Windows et macOS, avec sa propre fenêtre, sa propre icône et ses propres sauvegardes.

<a href="docs/assets/app.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/hero.jpg"><source type="image/avif" srcset="docs/assets/app.avif"><img src="docs/assets/app.webp" width="100%" alt="Un bureau Windows. Un double-clic sur l'icône « Trollvei 84 » ouvre un jeu de rallye dans sa propre fenêtre : son nom dans la barre de titre, son icône dans la barre des tâches. La voiture traverse une forêt d'automne mouillée, d'abord dans la fenêtre, puis en plein écran, vue du siège du pilote et de derrière. À la fin, la fenêtre se ferme et le bureau est de nouveau vide."></picture></a>

<sub>[RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) de [Matthew Abides](https://x.com/matthewabides), fait avec Claude Opus, ici en programme Windows construit avec Ignis. La vidéo est un enregistrement de l'écran d'une machine Windows louée, équipée d'une NVIDIA L40S. Le son, les attentes et des parties du trajet sont coupés, et c'est un script qui déplace la souris et appuie sur les touches ([télécharger la vidéo](https://github.com/seyoon-han/ignis/raw/main/docs/assets/app.mp4)). Le jeu est l'œuvre de son auteur, pas la nôtre ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).</sub>

Une personne et un agent de code ont fait ce jeu pour le navigateur et l'ont publié le 22 décembre 2026. Son auteur [écrit](https://github.com/matthewthedude/rallybench#how-it-was-made) (notre traduction) :

> Tout ce qui se trouve ici a été fait par Claude Opus, le modèle d'IA d'Anthropic, dans Claude Code et sous la direction de Matthew Abides : le film, le moteur de rendu, la physique, le son, les lettres du menu. Il n'y a aucun moteur de jeu derrière.

Nous n'avons modifié aucun de ses fichiers. C'est `ignis build` qui a produit le programme de la vidéo. L'auteur ne participe pas à Ignis et ne l'a pas recommandé.

**[Jouez-y dans votre navigateur](https://rallybenchbymatthewabides.xyz)**, sur la page de l'auteur, ou **[construisez le programme vous-même](examples/rallybench/)** (en anglais).

<a href="docs/assets/person-moving.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/person.jpg"><source type="image/avif" srcset="docs/assets/person-moving.avif"><img src="docs/assets/person-moving.webp" width="100%" alt="Une femme numérique aux boucles brunes et courtes, avec des taches de rousseur et un pull en maille grise, dans la lumière chaude d'une fenêtre. De profil, elle tourne la tête vers nous et cligne deux fois des yeux ; ses boucles suivent le mouvement."></picture></a>

<sub>Un personnage numérique en mouvement, rendu dans un build d'essai de notre navigateur ([télécharger la vidéo en 1440p](https://github.com/seyoon-han/ignis/raw/main/docs/assets/person-moving.mp4), 7 MB). Chaque image est telle que la page l'a dessinée, enregistrée une par une. Exécutée en temps réel sur une RTX 5090, la page a tenu 60 images par seconde en 2560×1440, après un bref accroc au démarrage. C'est une expérience : ni DLSS 5 ni le rendu de la peau, des yeux et des cheveux de cette femme ne sont dans cette préversion.</sub>

> [!IMPORTANT]
> **Ceci est une préversion.** Créer un jeu et y jouer dans Chrome prend quelques minutes. Pour en faire un programme, il faut notre runtime, et il n'y a pas encore de téléchargement : vous le compilez une fois depuis les sources (environ 100 GB de disque, 32 GB de mémoire, plusieurs heures). Le runtime ne se met pas encore à jour tout seul et n'avertit pas des sites de phishing : utilisez-le pour vos jeux, pas comme navigateur de tous les jours.

Le projet continue de grandir, et nous cherchons des personnes qui veulent le construire avec nous : [Rejoignez-nous](#rejoignez-nous).

## Pourquoi le web

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/way-fr-dark.svg">
  <img src="docs/assets/way-fr-light.svg" alt="Un schéma. Votre agent de code écrit le dossier de votre jeu et y joue. La commande ignis build en fait une page web, un programme Windows et un programme macOS : cela fonctionne aujourd'hui. Steam et l'Epic Games Store sont en cours. Linux et le Steam Deck sont prévus.">
</picture></p>

Les agents de code écrivent déjà des jeux entiers en three.js. Les grands moteurs ont été faits pour des gens qui travaillent à la main dans un éditeur, et une petite équipe dont l'agent écrit le code n'a pas besoin de la plupart de ce qu'ils contiennent. Ce qui manque à une telle équipe, c'est la dernière étape : un moyen de transformer le dossier en quelque chose qu'elle peut publier. C'est à cela que sert Ignis. Nous le faisons pour les petits et moyens studios et les développeurs indépendants.

C'est notre point de vue, tiré de notre propre travail. Les raisons sont faciles à vérifier :

- Tout le jeu est du texte dans un seul dossier, à côté de ses modèles et de ses sons. Un agent peut tout lire et tout modifier.
- Vous enregistrez un fichier, et le jeu en cours se recharge.
- L'agent peut lancer le jeu, le regarder, appuyer sur des touches et lire les erreurs [tout seul](#laissez-votre-agent-y-jouer).
- Vous choisissez la bibliothèque : three.js, Babylon.js, PlayCanvas, notre kit, ou aucune.
- Un seul dossier sert pour le web, Windows et macOS. Il n'y a pas de deuxième base de code.
- Ignis est gratuit, sous licence BSD, et ne prend aucune part de vos ventes. Votre jeu reste un dossier web ordinaire que vous pouvez emporter ailleurs.

## Commencer dans Chrome

Il vous faut [Rust](https://rustup.rs), les outils de compilation qu'il demande, et Chrome. Dans une copie de ce dépôt (environ 235 MB à télécharger, presque uniquement le jeu de rallye) :

```sh
cargo install --locked --path tool/build --bin ignis
ignis new my-game
ignis run my-game --browser "/Applications/Google Chrome.app"
```

Sous Windows, le navigateur est `"C:\Program Files\Google\Chrome\Application\chrome.exe"`. Vous obtenez une petite scène 3D où vous promener. Modifiez `my-game/web/game.js`, enregistrez, et elle se recharge ; les erreurs s'affichent dans le terminal. Ou dites à votre agent ce qu'il doit construire dans ce dossier.

Pour passer du dossier au programme, il faut le runtime. Vous le compilez à partir de Chromium avec [nos patchs](docs/PATCHES.md), et [`browser/build`](browser/README.md) a une commande unique pour cela. Nous avons fait une seule fois tout le chemin à partir d'un dossier vide, sous Linux, en compilant pour Windows. Cela a pris 20 minutes avec 96 threads de processeur ; comptez plusieurs heures sur un PC ordinaire. Nous ne l'avons pas encore fait sous Windows même ni sur un Mac : dites-nous où cela bloque. Ensuite, [votre première heure](docs/START.md) vous mène jusqu'à un jeu installé.

## Laissez votre agent y jouer

`ignis-mcp` est un petit serveur pour le Model Context Protocol. Avec lui, un agent ouvre votre jeu dans Chrome ou dans Ignis, prend des captures, appuie sur des touches, déplace une souris verrouillée ou une manette, lit la console et regarde l'intérieur d'une frame : passes, draw calls, shaders. Il fonctionne aujourd'hui sous Windows et macOS.

Une vraie session : on a demandé à l'agent de transformer le projet de départ en jardin clos, le soir, avec des lanternes qui s'allument quand le joueur les atteint. Il a écrit le code, ouvert le jeu et marché jusqu'à la première lanterne avec les touches. Ses propres captures montraient que le soir était trop clair et que des dalles du chemin s'interpénétraient ; il a corrigé les deux. Puis il a marché jusqu'aux autres lanternes, lu `lamps 5 of 5` sur la page et fait un programme macOS avec `ignis build`. [L'enregistrement complet](docs/agent-session.txt).

Le serveur est arrêté tant que vous ne le lancez pas. Chaque agent a son propre jeton et ne voit que ses propres onglets, et il ne peut pas regarder à l'intérieur d'un jeu fini et scellé. 115 vérifications réussissent sous macOS et 110 sous Windows ; sur 19 attaques par des pages hostiles, aucune n'aboutit. [Comment le configurer](mcp/README.md).

## Ce qui manque à un jeu web face à un build natif

| Ce qui manque | Ce que fait Ignis | État |
|---|---|---|
| N'importe qui peut modifier les fichiers | Les réunit dans un seul paquet signé. Chaque partie est vérifiée avant sa première utilisation, y compris pendant que le jeu tourne. Les fichiers restent lisibles. | ✅ Fonctionne aujourd'hui |
| Un onglet dans le navigateur de quelqu'un | Fait un programme avec sa propre fenêtre, son icône et son nom, pour Windows et macOS | ✅ Fonctionne aujourd'hui |
| Les sauvegardes disparaissent quand on nettoie le navigateur | Donne à chaque programme son propre dossier de données. Les sauvegardes restent quand une nouvelle version arrive. Dans 96 cas de fichiers verrouillés, de fichiers endommagés et de disques pleins, le runtime n'a supprimé aucune sauvegarde. | ✅ Fonctionne aujourd'hui |
| Chaque mise en ligne change le jeu sous les pieds du joueur | Pour les joueurs qui ont Ignis : installe le jeu par versions, vérifie d'abord le fichier entier et revient à la version précédente si la nouvelle est endommagée. 53 vérifications sous Windows et 47 sous macOS, avec de vraies fenêtres. | ✅ Fonctionne aujourd'hui |
| Pas de ray tracing matériel, pas d'upscaler | Ajoute les deux à WebGPU : des ray queries dans vos shaders, et DLSS ou MetalFX derrière un seul appel | ✅ Fonctionne aujourd'hui, [testé sur peu de cartes](#graphismes) |
| Un écran vide pendant la compilation des shaders | Le kit démarre avec un éclairage plus simple et bascule une seule fois, quand le reste est prêt | ✅ Fonctionne aujourd'hui |
| Aucun chemin vers une boutique | Écrit le dossier et les scripts pour un envoi sur Steam ou Epic | 🚧 En cours : [jamais essayé avec un vrai compte](#boutiques) |
| Pas de connexion, de succès ni d'amis de la boutique | Un seul petit ensemble d'appels en JavaScript pour les deux boutiques : connexion, succès, invitation d'amis dans un salon | 🚧 En cours : [testé avec des substituts, pas encore avec les vraies boutiques](#boutiques) |
| Le multijoueur par WebSocket : un paquet perdu retarde tout le reste | Des salons pour jeux web, chiffrés, par UDP. C'est votre serveur de jeu qui décide de ce qui est vrai. | 🔒 [Fonctionne dans nos builds](#le-multijoueur-et-le-module-de-sécurité), privé |
| Pas d'anti-triche | Un module de sécurité optionnel : vérifie le jeu avant et pendant son exécution, et répond à votre serveur de jeu | 🔒 [Fonctionne dans nos builds sous Windows](#le-multijoueur-et-le-module-de-sécurité), privé |

✅ *Fonctionne aujourd'hui* : le code est ici et a réussi nos tests. Certains de ces tests ne tournent encore que sur nos propres machines. Les programmes, les jeux installés, les ray queries et les upscalers ont besoin du runtime. 🔒 *Fonctionne dans nos builds* : cela tourne et a réussi nos tests chez nous, mais ce n'est pas dans la préversion et le code n'est pas public ; vous pouvez demander à l'essayer. 🚧 *En cours* : du code existe, mais il n'est pas dans la préversion ou n'a pas fait ses preuves.

## Pourquoi pas Electron ?

S'il vous faut une fenêtre autour d'une page web, ou les succès Steam ce mois-ci, prenez Electron. Il est mature et a des plugins pour cela.

Ignis modifie le moteur du navigateur lui-même. Vos shaders ont accès aux ray queries matérielles, et DLSS ou MetalFX n'est qu'un appel dans WebGPU. Le reste du tableau, vous pourriez l'assembler à la main ; ici, une seule commande signe le paquet, donne au programme son propre dossier de données et ferme l'accès aux outils de développement, et un agent peut jouer au jeu pendant que vous le construisez. La contrepartie, aujourd'hui : vous compilez vous-même le runtime.

## Un programme autonome

```sh
ignis build my-game
```

Cette commande produit deux choses : un programme qui embarque le runtime, et un petit fichier unique pour les joueurs qui ont déjà Ignis. Testé sous Windows x64 (Windows Server, les graphismes aussi sous Windows 11) et sur Apple silicon avec macOS 27.

Un dossier, deux chemins : le jeu de rallye en haut de cette page est une [page web](https://rallybenchbymatthewabides.xyz) pour tous ceux qui ont un navigateur et, à partir des mêmes fichiers, un programme Windows avec sa propre fenêtre, sa propre icône et sa place dans la barre des tâches. [Les étapes](examples/rallybench/). Tant que quelqu'un joue à un tel programme, l'écran reste allumé, même si seule une manette est utilisée.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/seal-fr-dark.svg">
  <img src="docs/assets/seal-fr-light.svg" alt="Quatre étapes. Vous signez avec une clé que vous seul détenez. Au démarrage, le lanceur vérifie le runtime. Pendant que le jeu tourne, chaque partie est vérifiée avant sa première utilisation. Si une partie a été modifiée, le runtime arrête le jeu.">
</picture></p>

**Ce que « scellé » veut dire.** Les fichiers du jeu sont signés avec une clé que vous seul détenez. Le lanceur vérifie le runtime au démarrage. Le runtime vérifie chaque partie du jeu avant sa première utilisation et arrête le jeu si une partie a été modifiée. Il n'y a ni barre d'adresse, ni outils de développement, ni extensions. Sur chaque système, nous avons essayé 25 options de démarrage, variables d'environnement et stratégies système qui agissent sur une fenêtre d'application ordinaire ; aucune n'a d'effet sur un jeu scellé. Le jeu ne peut contacter que les serveurs de votre liste (WebRTC n'est pas limité par cette liste).

**Ce que cela ne veut pas dire.** Vos fichiers ne sont pas cachés : une personne qui a le programme peut les lire. Chaque partie est vérifiée une fois, avant sa première utilisation, et la mémoire n'est pas vérifiée. L'ordinateur appartient au joueur : décidez donc sur votre serveur de ce qui compte, comme les scores, l'argent et les objets.

Un programme est volumineux, parce qu'il embarque un moteur de navigateur : environ 600 MB sur le disque sous Windows et 380 MB sous macOS. Vous construisez le programme Windows sous Windows et le programme macOS sur un Mac, et vous signez les deux avec vos propres certificats. Un programme garde le moteur avec lequel il a été construit jusqu'à ce que vous le reconstruisiez. [Versions, sauvegardes et signature](docs/PACKAGING.md).

<img src="docs/assets/updates.png" alt="Trois fenêtres de message, en anglais : faut-il mettre à jour Lamp Hunt de 1 à 2 ? La version 23 de Field Lamp était endommagée, la version 22 est de retour, avec vos sauvegardes. Broken Lamp n'a pas pu démarrer, réessayez.">

<sub>Ce que voit le joueur d'un jeu installé sous Windows : une nouvelle version, une version qui s'est révélée endommagée et un jeu qui ne démarre pas. Un programme autonome est mis à jour par vous ou par la boutique.</sub>

### Mon jeu doit-il utiliser votre couche réseau ?

Non. `fetch`, `WebSocket` et WebRTC fonctionnent comme dans n'importe quel navigateur. Dans un jeu fini, `fetch` et `WebSocket` contactent les serveurs que vous listez dans `ignis.game.json` ; WebRTC n'est pas limité par cette liste. Nos salons et le module de sécurité sont des parties séparées et optionnelles, pour les jeux qui en veulent.

### Mon jeu peut-il charger des choses en ligne, ou tout doit-il être dedans ?

Il peut charger des choses. Votre code est dans le programme et il est vérifié. Les modèles, les textures, la musique et les données peuvent aussi venir des serveurs de votre liste, si ces serveurs l'autorisent (CORS) ; ce qui vient de là n'est pas vérifié par le sceau. Le joueur ne voit que votre jeu : pas de barre d'adresse, pas d'onglets, pas d'outils de développement.

Charger le code du jeu lui-même depuis un serveur n'est pas proposé aujourd'hui. [Ce qu'un jeu scellé ne peut pas faire non plus](docs/PACKAGING.md#what-a-sealed-game-cannot-do).

### Avec three.js

Donnez votre dossier à `ignis build` tel quel. Une page avec une import map n'a pas besoin de bundler, et le dossier que Vite écrit convient aussi. Nous avons empaqueté des exemples officiels de three.js (release 181) sans changer une ligne : un avec des addons, un avec un modèle Draco, un avec des textures KTX2 et de la géométrie Meshopt, et un qui dessine avec `WebGPURenderer`. Avec un build Vite et deux autres import maps, cela fait sept pages. En tant que programmes, elles démarrent, dessinent et gardent la sauvegarde dans la version suivante : 77 vérifications sous Windows, réseau coupé, et 63 sous macOS.

- Si l'import map pointe vers un autre serveur, le build s'arrête et le dit : ajoutez `--fetch`. Les scripts sont téléchargés une fois dans votre programme, et un hash de chacun est noté. L'option ne prend que les scripts : mettez les décodeurs dans votre dossier, et aussi les modèles et les textures s'ils ne viennent pas d'un serveur de votre liste.
- `MeshoptDecoder.useWorkers()` et les autres workers créés à partir de texte ne fonctionnent pas dans un jeu scellé. N'utilisez pas cet appel.

Votre jeu n'obtient pas de lui-même le ray tracing ou un upscaler. Vous les appelez depuis votre propre code WebGPU, ou vous dessinez avec notre kit. Un adaptateur pour three.js est [recherché](CONTRIBUTING.md#where-we-look-for-people).

### Avec un autre moteur

Si votre moteur vous donne déjà le build natif qu'il vous faut, gardez-le. Ignis est pour le jeu qui n'existe que pour le web, et pour le prochain.

| Moteur | Exports web que nous avons empaquetés |
|---|---|
| Unity | Sans compression, Gzip, Gzip avec fallback, Brotli, template PWA, WebGPU |
| Godot 4 | Avec threads, sans threads, PWA |
| three.js, PlayCanvas | Vite |
| Babylon.js | webpack |

Ces douze exports sont passés par `ignis build`. Pour les variantes Gzip, Brotli, PWA et WebGPU d'Unity, nous avons d'abord changé quelques lignes d'un export public ; les autres n'ont demandé aucune autre étape. En tant que programmes, ils démarrent, dessinent, sauvegardent et gardent la sauvegarde dans la version suivante : 142 vérifications sous Windows, réseau coupé, et 118 sous macOS. En tant que pages ordinaires, 45 démos publiques de dix moteurs ont tourné dans le runtime sur les deux systèmes. Non testés : Unreal Engine, Construct, et une vraie manette dans ces exports.

## Boutiques

`ignis build my-game --channel steam` écrit le dossier d'envoi, `app_build.vdf` et les scripts de depot, réglés pour qu'une première exécution n'envoie rien. Nous ne l'avons pas essayé avec un vrai compte Steam. Si vous y avez une application et voulez bien l'essayer avec nous, [dites-le-nous](CONTRIBUTING.md#game-developers). Pour les autres boutiques, vous avez un dossier ordinaire sous Windows et un `.app` sous macOS.

**Steam et Epic, en cours.** Votre jeu s'adresse à un seul module pour la boutique : qui joue (un ticket que votre serveur vérifie), les succès, la langue et l'invitation d'amis dans un salon. Les mêmes lignes de code marchent dans les deux boutiques, et sur un site web le module dit simplement qu'il n'y a pas de boutique. La bibliothèque de la boutique tourne dans un petit processus à part ; si elle plante, le jeu ne s'arrête pas. Tout cela a réussi nos tests sous Windows et macOS avec des substituts que nous avons écrits à la place des bibliothèques des boutiques. Aucune vraie boutique ne l'a encore vu. L'overlay n'est pas dessiné par-dessus le jeu. Ce que demande une boutique, les appels et l'envoi : [docs/STORES.md](docs/STORES.md) (en anglais).

## Le multijoueur et le module de sécurité

Les deux tournent aujourd'hui dans nos propres builds d'Ignis ; ni l'un ni l'autre n'est dans la préversion. Leur code n'est pas public, parce que des détails aideraient ceux qui attaquent les jeux. Nous les donnons d'abord à quelques studios choisis. Pour en essayer un, [remplissez ce formulaire](../../issues/new?template=modules.yml).

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/play-fr-dark.svg">
  <img src="docs/assets/play-fr-light.svg" alt="Les joueurs sous Windows et macOS parlent à votre serveur de jeu par UDP chiffré, un joueur dans un navigateur par WebSocket. Le serveur reçoit les entrées de chaque joueur, décide de ce qui se passe et le dit à tout le monde. Le module de sécurité, une partie optionnelle, donne au serveur une réponse signée sur un joueur.">
</picture></p>

**Multijoueur.** Des salons pour jeux web, sous Windows et macOS. Les pages envoient les entrées du joueur, et votre serveur de jeu décide de ce qui se passe ; un projet de départ en TypeScript montre comment. Dans Ignis, le trafic est de l'UDP chiffré ; dans les autres navigateurs, le même code de jeu passe par WebSocket. Nous avons testé le moteur réseau seul sur un réseau émulé, avec 200 objets en mouvement, et avec 25 ms de délai et 5 % de paquets perdus sur chaque moitié du trajet : 99 positions sur 100 dataient d'au plus 119 ms. Avec 200 clients de test dans un salon, tous étaient de retour environ 9 s après un redémarrage du serveur. Il reste à faire : la connexion par compte dans les jeux finis, qui ne peuvent aujourd'hui rejoindre qu'un serveur ouvert à tous, et de vrais joueurs sur de vraies lignes internet.

**Module de sécurité (anti-triche).** Il vérifie chaque fichier du programme avant le démarrage, surveille le jeu en cours pour y repérer du code modifié et des programmes étrangers au jeu, et donne à votre serveur de jeu une réponse signée sur un joueur qui se connecte. Sous Windows, il peut aussi prouver, avec la puce de sécurité du PC, comment le PC a été démarré. Rien du module ne continue à tourner une fois le jeu fermé. Sur le seul PC Windows 11 que nous avons mesuré, avec un serveur de test sur le même PC, un jeu démarre 0.3 à 0.4 s plus tard, le module prend moins d'un demi pour cent d'un cœur de processeur, et sur 100 démarrages normaux aucun joueur honnête n'a été refusé. Mais le 24 décembre, un nouveau test a révélé un défaut : dans certaines situations, le jeu d'un joueur honnête est arrêté au bout d'environ 30 secondes ; la correction est en cours de test. Sous macOS, il n'est pas encore relié au navigateur. Aucun programme sur l'ordinateur d'un joueur ne peut arrêter tous les tricheurs, et quelqu'un qui a le contrôle total de son propre PC peut encore contourner celui-ci : ce qui compte doit être décidé sur le serveur du jeu.

[Ce que font les deux parties, comment nous avons mesuré, et ce qui manque encore](docs/MODULES.md) (en anglais).

À part ces deux parties, tout est ouvert ici, et votre jeu tourne sans elles. Nous développons le module de sécurité avec des personnes choisies.

Nous prévoyons d'utiliser les modèles d'OpenAI et d'Anthropic orientés sécurité pour ce travail de sécurité. C'est notre intention ; aucune des deux entreprises ne participe au projet. Nous cherchons des personnes qui ont l'expérience de la défense. Si c'est votre point fort, nous serions heureux d'avoir de vos nouvelles : [comment participer](CONTRIBUTING.md#the-private-security-work).

## Graphismes

<img src="docs/assets/room.jpg" alt="Une pièce ensoleillée : un buste en marbre, des livres, un appareil photo, des lunettes et une coupe de fruits sur une table en bois">

<sub>Rendu en path tracing par le kit dans un Chrome 159 non modifié sur un Mac. Modèles, textures et ciel : Poly Haven.</sub>

Le kit, ce sont des modules JavaScript et des shaders : pas d'étape de build, pas de dépendances. Rien ne vous oblige à l'utiliser.

```js
import { createKit, quat } from './kit/index.js';
const kit = await createKit({ canvas, quality: 'auto' });  // regarde le navigateur et la carte
const world = await kit.load('level.glb');                 // glTF 2.0
const crate = world.add('crate', { rotation: quat.fromAxisAngle([0, 1, 0], 1), scale: 1.2 });
kit.sky = { hdr: 'sky.hdr', sun: { direction: [-0.5, -0.6, -0.4], strength: 1 } };
kit.camera.set({ position: [0, 1.7, 5], target: [0, 1, 0], fov: 60 });
function tick(t) {
  crate.position = [Math.sin(t / 1000), 0, 2]; kit.frame(1 / 60); requestAnimationFrame(tick);
}
requestAnimationFrame(tick);
```

Les ray queries matérielles et les upscalers n'existent que dans le runtime, et seulement pour les jeux. Sans eux, le kit prend d'autres chemins : les mêmes fichiers tournent donc dans un navigateur qui a WebGPU. Nous avons testé le kit dans Chrome 159 ; Safari, Edge et Firefox restent des [tâches ouvertes](CONTRIBUTING.md#first-tasks).

| Technique | Où | État |
|---|---|---|
| Ray queries pour vos propres shaders WGSL | Runtime, Windows et macOS | ✅ Fonctionne aujourd'hui |
| DLSS super resolution et ray reconstruction (SDK 310.9.16) | Runtime, NVIDIA RTX sous Windows | ✅ Fonctionne aujourd'hui |
| Upscaler MetalFX (à partir de macOS 14.4) et débruiteur MetalFX (à partir de macOS 26) ; testés sous macOS 27 | Runtime, Apple silicon | ✅ Fonctionne aujourd'hui |
| FSR 3.1.6 | Runtime, autres cartes sous Windows | 🚧 En cours : tourne sans rien installer d'autre, mais jamais essayé sur une carte AMD ou Intel |
| Éclairage en path tracing, dans des compute shaders ou avec le matériel de ray tracing de la carte | WebGPU ; matériel dans le runtime | ✅ Fonctionne aujourd'hui |
| Éclairage par champs de distance, pour les cartes qui ne peuvent pas tracer assez de rayons | WebGPU | ✅ Fonctionne aujourd'hui |
| Rastérisation avec ombres du soleil et des lampes et une grille de light probes | WebGPU | ✅ Fonctionne aujourd'hui |
| Notre propre débruiteur et upscaler temporel | WebGPU | ✅ Fonctionne aujourd'hui |
| Niveau de détail par clusters pour les meshes scannés, essayé avec deux milliards de triangles en comptant chaque copie | WebGPU | ✅ Fonctionne aujourd'hui |
| Personnages skinnés, blend shapes, mélange de clips, particules, verre, découpes alpha | WebGPU | ✅ Fonctionne aujourd'hui |
| Peau, yeux et cheveux en strands | WebGPU | 🚧 En cours, pas dans la préversion |

Cartes que nous avons testées : RTX 5090, L40S, Apple M5 Max et M2 Max. DLSS 5 : une expérience, pas dans les patchs de cette préversion. 88 vérifications envoient des appels incorrects et dangereux aux ray queries et à l'upscaler : la page reçoit une erreur, et rien ne plante.

<img src="docs/assets/upscale.jpg" alt="Deux fois la même table. À gauche : dessinée en 2560 par 1440 avec notre propre débruiteur. À droite : dessinée en 1280 par 720 et reconstruite avec DLSS ray reconstruction.">

<sub>Une scène en mouvement dans le runtime, sur une RTX 5090. À gauche : tracée en 2560x1440, notre propre débruiteur. À droite : tracée en 1280x720, DLSS ray reconstruction.</sub>

### Personnages

Le kit dessine des personnages à partir de fichiers glTF : meshes skinnés avec un squelette, blend shapes pour le visage, clips d'animation et textures. Il garde les quatre os les plus influents de chaque point et refuse un mesh de plus de 512 blend shapes.

**MetaHuman.** Exporté en glTF par Unreal Engine ou Blender, un MetaHuman se compose de ces mêmes éléments ; le kit devrait donc le dessiner. Nous n'avons pas encore essayé un tel export. Les cheveux en strands, la logique du rig facial et les matériaux en couches de la peau et des yeux ne suivent pas. Envie d'être la première personne à essayer ? C'est la [tâche 9](CONTRIBUTING.md#first-tasks). MetaHuman est un produit d'Epic Games ; ce projet n'a aucun lien avec cette société.

## Un jeu est-il plus rapide ou plus lent dans Ignis ?

Sur un PC puissant avec une RTX 5090, un jeu tourne à peu près aussi vite dans Ignis que dans Chrome et Edge, et c'est Edge qui démarre avec le plus de fluidité. Sur un ordinateur à 8 threads de processeur, un jeu saccade beaucoup moins dans Ignis pendant son chargement. Cet ordinateur était un serveur loué avec une L40S, pas un PC de jeu habituel. Nous n'avons pas mesuré de PC ordinaire à 8 threads.

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-fr-dark.svg">
  <img src="docs/assets/speed-fr-light.svg" alt="Des barres pour Ignis, Chrome et Edge sur deux ordinateurs. Sur le PC avec une RTX 5090, les images par seconde sont à peu près les mêmes, et c'est Edge qui perd le moins de temps en saccades. Sur le serveur à 8 threads, Ignis perd bien moins de temps en saccades que les deux autres, et fait moins d'images par seconde pendant qu'il compile des shaders. Les chiffres sont dans docs/SPEED.md.">
</picture></p>

<details>
<summary>Les chiffres en tableau</summary>

| Ordinateur | Mesure | Ignis | Chrome 159 | Edge 159 | Résultat pour Ignis |
|---|---|---|---|---|---|
| RTX 5090 | Jeu de rallye, 3840×2160 : images par seconde | 169 (168-170) | 167 (166-167) | 167 (166-167) | 1 % de plus que Chrome et Edge ² |
| RTX 5090 | Jeu de rallye, 2560×1440 : images par seconde | 282 (270-282) | 270 (266-280) | 270 (268-280) | équivalent |
| RTX 5090 | Jeu de rallye, 3840×2160 : de l'ouverture de la page à la première image, s | 7.14 (7.04-7.20) | 6.98 (6.81-7.10) | 7.43 (7.42-7.54) | équivalent à Chrome, 4 % plus tôt qu'Edge |
| RTX 5090 | Jeu de rallye, 2560×1440 : temps perdu en saccades, ms | 502 (442-565) | 605 (588-662) | 384 (367-408) | 17 % de moins que Chrome, 31 % de plus qu'Edge |
| RTX 5090 | Jeu de rallye, 3840×2160 : les 1 % d'images les plus lentes, ms | 17.1 (15.1-20.3) | 16.9 (16.0-21.9) | 13.0 (12.0-14.4) | équivalent à Chrome, 32 % plus long qu'Edge |
| L40S | Jeu de rallye, 3840×2160 : images par seconde | 112 (110-114) | 102 (101-102) | 102 (100-102) | 10 % de plus que Chrome, 11 % de plus qu'Edge ¹ |
| L40S | Jeu de rallye, 2560×1440 : images par seconde pendant qu'Ignis compile encore | 155 (153-158) | 178 (177-183) | 173 (173-184) | 13 % de moins que Chrome, 10 % de moins qu'Edge |
| L40S | Jeu de rallye, 3840×2160 : temps perdu en saccades, ms | 274 (249-299) | 1687 (919-1784) | 1788 (1002-2164) | 6.2 fois moins que Chrome, 6.5 fois moins qu'Edge |

</details>

<sub>¹ C'est le nom du fichier qui fait cette différence, pas notre travail : dans une nouvelle mesure avec les noms échangés, Ignis nommé `chrome.exe` a fait 101 images par seconde, autant que Chrome dans le même test, et Chrome nommé `ignis.exe` en a fait 110. ² Nous n'avons pas testé si le nom du fichier fait aussi cette différence.</sub>

- **Pourquoi il saccade moins sur le serveur :** Ignis compile les shaders avec une priorité plus basse que le travail du jeu lui-même, sur six threads au plus. Avec 8 threads, cela prend plus de temps, et tant que ce n'est pas fini, Ignis fait moins d'images par seconde en 2560×1440.
- **Première image :** sur le PC, elle arrive 0.16 s plus tard que dans Chrome (médiane). Les plages se chevauchent, et nous n'en connaissons pas encore la raison.
- **Comment nous avons mesuré :** le jeu est [RallyBench: Trollvei 84](https://github.com/matthewthedude/rallybench) de Matthew Abides, fichiers inchangés. Un script lance l'image suivante dès que la précédente est finie ; une image ici n'est donc pas une image à l'écran. Chaque mesure est un premier démarrage avec les caches du navigateur vides ; nous n'avons pas mesuré de deuxième démarrage. Après avoir vu une partie des chiffres, nous avons changé les lignes sur les saccades pour compter la mesure entière.
- Médiane (minimum-maximum) de 5 mesures sur le PC et de 3 sur le serveur, deux fois plus pour Ignis, le 24 décembre 2026. « Équivalent » veut dire que les plages se chevauchent. Chrome 159.0.8154.113, Edge 159.0.4402.72 sur le PC et 159.0.4402.78 sur le serveur, une préversion d'Ignis sur Chromium 159.0.8154.113.
- C'est une page dans le navigateur, un jeu, deux ordinateurs. Cela ne dit rien des cartes AMD ou Intel, ni de macOS. Toutes les lignes, les conditions et ce à quoi nous avons renoncé : [docs/SPEED.md](docs/SPEED.md).

## Ce qui manque, et la suite

La suite, dans un ordre qui peut changer :

1. Un runtime signé à télécharger, avec des mises à jour de sécurité.
2. Un premier vrai envoi sur Steam et sur Epic, avec connexion, succès et amis. L'overlay vient après.
3. Linux et le Steam Deck.

Les endroits que nous connaissons où un jeu fini montre encore notre nom : sous Windows, son fichier de programme s'appelle `ignis.exe`, comme le montre l'onglet Détails du Gestionnaire des tâches. Sur un Mac, ses processus auxiliaires s'appellent « Ignis Helper » dans le Moniteur d'activité. Si les fichiers d'un jeu sont si endommagés que son nom est illisible, le message qui le signale a pour titre « Ignis ».

Il manque aussi : des tests sur des cartes AMD et Intel, des builds signés avec de vrais certificats Windows et Apple, les téléphones et les consoles. Les jeux installés se mettent à jour tout seuls sous Windows ; sur Mac, nous avons prouvé chaque partie, pas encore le chemin complet. Beaucoup de nos tests sont écrits pour nos propres machines et ne sont pas encore dans ce dépôt.

## Rejoignez-nous

Nous sommes une petite équipe, et les listes ci-dessus montrent où nous avons besoin d'aide. Nous cherchons :

- des développeurs de jeux qui empaquettent un vrai jeu et nous disent ce qui casse
- des personnes qui connaissent les graphismes, Chromium, Windows, macOS, Rust ou le réseau
- des personnes qui écrivent clairement
- des personnes qui ont l'expérience de la défense de logiciels, pour le travail de sécurité privé

[CONTRIBUTING.md](CONTRIBUTING.md) propose de premières tâches qui ne demandent aucune de nos machines. Signaler qu'un jeu ne tourne pas, c'est déjà contribuer : [il y a un formulaire pour cela](../../issues/new?template=game.yml).

Vous avez trouvé une faille de sécurité ? Merci de [la signaler en privé](SECURITY.md).

## Comment c'est construit

<p><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-fr-dark.svg">
  <img src="docs/assets/how-fr-light.svg" alt="Votre agent de code écrit le dossier de votre jeu et y joue. L'outil ignis en fait une version web, un jeu installé et un programme. Le kit est à l'intérieur du jeu, le runtime sous le jeu installé et le programme. Le multijoueur et le module de sécurité sont des parties privées et optionnelles.">
</picture></p>

| Dossier | Ce que c'est |
|---|---|
| [`kit/`](kit/README.md) | Le kit graphique : JavaScript et WGSL |
| [`tool/`](tool/README.md) | La commande `ignis` et le lanceur : Rust |
| [`mcp/`](mcp/README.md) | Le serveur pour les agents : Rust |
| [`browser/`](browser/README.md) | Le runtime : les [patchs](docs/PATCHES.md) pour Chromium 159 et le script de build |
| [`examples/`](examples/README.md), [`tests/`](tests/README.md) | Le jeu de rallye de Matthew Abides, de petits exemples de notre part ; des pages qui testent le runtime |
| [`docs/`](docs/START.md) | [Première heure](docs/START.md), [graphismes](docs/GRAPHICS.md), [empaquetage](docs/PACKAGING.md), [boutiques](docs/STORES.md), [patchs](docs/PATCHES.md), [vitesse](docs/SPEED.md) |

## Licence

[BSD 3-Clause](LICENSE) pour notre propre travail. Le jeu dans [`examples/rallybench/game/`](examples/rallybench/README.md) appartient à Matthew Abides et garde ses propres licences. Les patchs modifient Chromium, qui a ses propres licences. DLSS, FSR et MetalFX appartiennent à NVIDIA, AMD et Apple et ne font pas partie de ce dépôt ; le script de build va chercher les deux premiers.
