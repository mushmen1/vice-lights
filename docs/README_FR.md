# Vice Lights

> [!NOTE]
> Variante non officielle de [Vice Lights](https://github.com/corgan2222/vice-lights) de corgan2222 (licence MIT). Tout le mérite du mod original lui revient. Mes ajouts ont été faits avec l'aide de Claude (IA). Ce qui est différent : voir le [journal des changements](../CHANGELOG.md) (en anglais).
>
> Un problème avec cette version ? [Signale-le ici](https://github.com/mushmen1/vice-lights/issues), pas à corgan2222. Dis ta version du mod, ton lanceur et tes appareils.

**Ton PC et ta chambre s'allument avec GTA VI.** Lumières de police, ciel de Leonida, battement de cœur quand tu es presque mort.

[English](../README.md) · [Deutsch](README_DE.md) · [Changements](../CHANGELOG.md) · [Vidéo avec le son](media/tour.mp4) · **[Essayer les effets dans ton navigateur](https://corgan2222.github.io/vice-lights/)** (version originale)

<img src="media/header.webp" width="100%" alt="Un bureau avec un PC, un clavier et des lampes qui changent avec le jeu : ambilight, audio, explosion, police, santé basse">

<sub>Une chambre en images de synthèse. Les lampes et le PC montrent exactement ce que le mod leur envoie ; les images à l'écran sont les nôtres, pas celles du jeu.</sub>

## Événement du jeu → RGB du PC → lumières de la pièce

Vice Lights lit ce qui se passe dans GTA VI vingt fois par seconde et répond avec de la lumière, à deux endroits :

- **Ton PC :** clavier, souris, ventilateurs, mémoire, bandes, écran, manette PS5
- **Ta pièce :** lampes, bandes lumineuses, plafonniers

<img src="media/hardware.webp" width="100%" alt="Ton PC : Corsair iCUE, OpenRGB. Ta pièce : Home Assistant, Philips Hue. Matériel pris en charge : Corsair, DualSense, Razer, Logitech, ROCCAT, ASUS, MSI, SteelSeries, HyperX, NZXT, Cooler Master et bien d'autres">

- OpenRGB couvre beaucoup d'autres marques, comme Gigabyte, ASRock, Lian Li, Thermaltake, EVGA et Wooting : [liste des appareils](https://openrgb.org/devices.html)
- Razer fonctionne aussi avec Synapse (Razer Chroma), à titre expérimental

Utilise seulement le PC, seulement la pièce, ou les deux.

## Ce que cette variante ajoute

- **Clavier et souris** choisis séparément pour chaque effet
- **Étoiles de recherche** sur F1 à F6, comme le jeu les dessine
- **Stations de radio :** chacune a sa propre image animée sur le clavier, et les couleurs de cette image sur la souris, les autres lumières du PC et les ampoules. Les cinq podcasts aussi
- **Chansons :** une vague douce quand une nouvelle commence, et F7 à F12 montrent où elle est rendue
- **À ton goût :** combien comptent les basses, les voix et les aigus, la vitesse des images et leur luminosité, pour toutes les stations ou pour une seule
- **Clubs :** les lumières suivent la vraie musique de six clubs du jeu, sans tirs, voix ni autres programmes, et le son des lieux que tu ajoutes
- **Effets des clubs :** cinq pour chacun des neuf lieux, comme une porte de coffre, une boule disco ou une pluie de billets, où les basses, les médiums et les aigus font chacun bouger une partie. Six façons de suivre pour les lampes de la pièce, et une luminosité à part pour chaque lumière
- **« Busted » :** un effet à lui quand tu te fais arrêter
- **Seuils** réglables pour la santé critique, le compteur de vitesse et les dégâts du moteur
- **Les effets propres à OpenRGB** s'arrêtent pendant que le mod a les lumières, et repartent ensuite
- **Français** dans les réglages et dans le menu en jeu

La liste complète, avec ce qui a été testé, est dans le [journal des changements](../CHANGELOG.md).

## Ce que tu vois

**Ton écran et ton son**

<table><tr>
  <td align="center"><img src="media/effect-ambilight.webp" width="380" alt="La pièce passe du rose du couchant au bleu de la mer avec l'écran"><br><b>Ambilight</b><br><sub>prend les couleurs de ton écran</sub></td>
  <td align="center"><img src="media/effect-music.webp" width="380" alt="Les lumières bougent avec la musique"><br><b>Audio</b><br><sub>bouge avec ton son</sub></td>
</tr></table>

**Événements du jeu**

<table><tr>
  <td align="center"><img src="media/effect-police.webp" width="240" alt="La pièce clignote en rouge et bleu"><br><b>Police</b><br><sub>plus vite à chaque étoile</sub></td>
  <td align="center"><img src="media/effect-shots.webp" width="240" alt="La pièce clignote à chaque tir"><br><b>Tirs</b><br><sub>chaque tir est un éclair</sub></td>
  <td align="center"><img src="media/effect-fire.webp" width="240" alt="Des flammes passent sur toutes les lumières de la pièce"><br><b>Feu</b><br><sub>quand tu brûles</sub></td>
</tr></table>
<table><tr>
  <td align="center"><img src="media/effect-blast.webp" width="182" alt="La pièce s'illumine puis reste orange"><br><b>Explosions</b><br><sub>un éclair qui refroidit</sub></td>
  <td align="center"><img src="media/effect-low.webp" width="182" alt="La pièce bat en rouge"><br><b>Santé basse</b><br><sub>bat comme ton cœur</sub></td>
  <td align="center"><img src="media/effect-storm.webp" width="182" alt="Un éclair remplit une pièce bleu foncé"><br><b>Orage</b><br><sub>pluie et éclairs</sub></td>
  <td align="center"><img src="media/effect-water.webp" width="182" alt="De lentes vagues bleues traversent la pièce"><br><b>Sous l'eau</b><br><sub>des vagues d'un mur à l'autre</sub></td>
</tr></table>

<img src="media/pc.webp" width="330" align="right" alt="Les ventilateurs, la mémoire, la carte graphique et les bandes d'un PC dans différents effets">

Et aussi :

- **Toi :** coups reçus, mort, argent, passage de Jason à Lucia
- **Le monde :** heure du jour, nuits néon, vent, neige
- **En voiture :** l'image et les couleurs de la station de radio, le sol comme compteur de vitesse, les grands sauts, et un avertissement quand le moteur lâche
- **Dans les airs :** bleu ciel en parachute, ou très haut en hélicoptère ou en avion

Chaque effet a son propre interrupteur, et tu choisis où il joue : clavier, souris, reste du PC, plafond, côtés, sol.

<br clear="right">

## Ton jeu dans Home Assistant

**Leonida en direct sur ton tableau de bord.** Sur la tablette au mur ou le téléphone dans ta main : ce qui tourne, depuis combien de temps tu joues aujourd'hui, et à quel point ton PC travaille.

<table><tr>
  <td align="center"><a href="https://github.com/corgan2222/lovelace-ps-export-bridge-card"><img src="media/ha-now-playing.webp" width="400" alt="Une carte : Grand Theft Auto VI est en cours, le temps de jeu, et les images par seconde avec leur courbe"></a><br><b>En cours</b><br><sub>ta partie, ta journée, tes images par seconde</sub></td>
  <td align="center"><a href="https://github.com/corgan2222/lovelace-ps-export-bridge-card"><img src="media/ha-dashboard.webp" width="400" alt="Une page complète : le jeu en cours, des jauges pour la température, le processeur, le ventilateur et la carte graphique, et le temps de jeu"></a><br><b>La page complète</b><br><sub>jeu, jauges et temps de jeu sur une carte</sub></td>
</tr></table>

**Toute ta partie suit.** Étoiles, santé, argent, Jason ou Lucia, vitesse, météo de Leonida, et chaque pas vers les 100 %. Affiche-les sur ton tableau de bord, ou laisse ta maison y réagir.

- **[PS Export Bridge](https://github.com/corgan2222/ha-ps-export-bridge)** est l'intégration gratuite qui amène ton jeu dans Home Assistant
- **[Les cartes PS Export Bridge](https://github.com/corgan2222/lovelace-ps-export-bridge-card)** sont celles des images. Elles viennent avec l'intégration : choisis ton PC comme appareil, et c'est fait
- **Facultatif, et déjà dans le mod.** Vice Lights trouve l'intégration tout seul et demande d'abord. Sans ton accord, rien n'est envoyé

Tu joues aussi sur PS5 ? Elle a droit aux mêmes cartes.

## Installation

Il te faut Windows et GTA VI sur un lanceur PC avec VISE ou ViceHook. Cette variante a été testée sur Darner avec VISE.

### 1. Installer le mod

> [!IMPORTANT]
> Cette variante n'a pas encore de téléchargement prêt à l'emploi : il faut [la compiler](#compiler). Le `.zip` de la [page de corgan2222](https://github.com/corgan2222/vice-lights/releases/latest) est le mod **original**, sans les ajouts ci-dessus.

- Avec `ViceLights.exe` : ouvre-le et clique sur **Installer** à côté de ton lanceur
- À la main : copie `ViceLights.asi` dans les plugins de ton chargeur
- Avec un gestionnaire de mods comme Palm : donne-lui le `.zip` que la compilation produit

### 2. Ouvrir les réglages

- Lance le jeu et appuie sur **Fin** (End). Sur la page **Infos**, choisis **Ouvrir les réglages**
- Les réglages s'ouvrent dans ton navigateur, à `http://127.0.0.1:47823`. La page vient du mod : seul ce PC peut la voir, et seulement pendant que le jeu tourne

### 3. Connecter ton PC

- **Corsair :** ouvre iCUE et autorise le contrôle par SDK dans ses réglages
- **Autres marques :** installe [OpenRGB](https://openrgb.org). Le mod le trouve et le démarre
- **Manette PS5 :** branche-la ou associe-la, rien d'autre à faire

La page montre chaque appareil trouvé, avec un bouton pour allumer celui que tu veux vérifier.

<img src="media/connect-pc.webp" width="640" alt="La page des réglages : les appareils du PC trouvés, chacun avec un bouton de test">

### 4. Connecter ta pièce

Va dans la partie de la pièce et choisis ton chemin. Un seul des deux suffit.

**Philips Hue**

1. Choisis **Philips Hue** et lance la recherche
2. Appuie sur le bouton rond de ton pont Hue. Il se connecte tout seul

<img src="media/connect-hue.webp" width="640" alt="La page des réglages : un pont Hue a été trouvé, et la page attend son bouton rond">

**Home Assistant**

1. Choisis **Home Assistant** et lance la recherche, ou écris son adresse, comme `http://homeassistant.local:8123`
2. Connecte-toi sur la page de Home Assistant. Le mod ne voit jamais ton mot de passe

<img src="media/connect-ha.webp" width="640" alt="La page des réglages : l'adresse de Home Assistant et le bouton pour se connecter">

**Ensuite, pour les deux**

3. Coche les lumières que Vice Lights peut utiliser. Il ne touche pas aux autres
4. Glisse chaque lumière là où elle est dans ta pièce, pour que la gauche du jeu soit à ta gauche

<img src="media/settings-room.webp" width="640" alt="La page des réglages : un plan de la pièce avec cinq lampes autour de l'écran">

### 5. Essayer

Dans la partie des effets, clique sur le bouton de test à côté d'un effet. Chaque changement compte tout de suite.

<img src="media/settings-effects.webp" width="640" alt="La page des réglages : les effets avec un interrupteur, un bouton de test et les endroits où ils jouent">

<sub>Les images des réglages et du menu viennent de la version originale, en anglais.</sub>

## Le mod ou ViceLights.exe ?

**Le mod seul suffit.** Il tourne dans le jeu et fait toutes les lumières. `ViceLights.exe` est un programme en plus, avec les mêmes réglages.

| | Mod seul | Avec ViceLights.exe |
|---|---|---|
| Tous les effets sur le PC et dans la pièce | oui | oui |
| Réglages | dans le navigateur, pendant que le jeu tourne | dans leur propre fenêtre, en tout temps |
| Essayer les effets sans le jeu | non | oui, avec une visite guidée |
| Installer | à la main | en un clic |
| Obtenir OpenRGB | tu l'installes | en un clic |
| Lampes après un plantage du jeu | rétablies au prochain démarrage du jeu | rétablies tout de suite |

## Dans le jeu

<img src="media/menu.webp" width="100%" alt="Le menu de Vice Lights avec des interrupteurs pour l'égaliseur, l'ambilight et la luminosité">

<sub>Le menu tel que la version originale le dessine, sur une image à nous.</sub>

- **Fin** (End) ouvre le menu, au clavier, à la souris ou à la manette. Tu peux choisir une autre touche
- L'**ambilight** s'allume et s'éteint ici
- La page **Musique** règle ce que chaque lumière montre quand la radio joue
- La page **Clubs** règle l'effet de chaque club, les lampes et la luminosité dans les clubs
- La page **Stations** règle comment les stations bougent et leur luminosité, toutes ensemble ou une par une

## Bon à savoir

- Tes lampes reviennent comme avant quand tu arrêtes de jouer. En pause ou sur la carte du jeu, toutes les lumières montrent ce qu'elles montrent quand rien ne se passe
- L'option **sans flashs** remplace chaque flash par un fondu lent, ou par rien
- Le mod ne contient aucun fichier du jeu et n'en change aucun. Il lit la mémoire du jeu et n'y écrit que dans un cas : « Musique seule » fait passer le son de la radio et des clubs par le mod, pour le copier
- Pas de compte, pas de télémétrie. Le son et l'écran ne sont jamais enregistrés
- Les programmes qui se disputent les lumières, comme Synapse ou G HUB, ne sont fermés que si tu dis oui, puis relancés ensuite

## Quelque chose ne s'allume pas ?

- **Corsair :** ouvre iCUE et autorise le contrôle par SDK dans ses réglages
- **Autres marques :** installe OpenRGB. Le mod le trouve et le démarre ; sinon, démarre-le avec son serveur SDK activé
- **Les lampes sont restées comme au moment d'un plantage :** relance le jeu, ou ouvre `ViceLights.exe` une fois
- **Le navigateur ne s'ouvre pas :** écris l'adresse que le menu affiche

## Compiler

- `cargo test --workspace` lance les tests
- `pwsh tools/build.ps1` construit tout dans `dist`

## Crédits

- [MIT](../LICENSE). Mod original de [corgan2222](https://github.com/corgan2222/vice-lights), né de [Keyboard RGB for GTA VI](https://github.com/KrcBulve/gta-vi-keyboard-rgb) de KrcBulve
- Les numéros des épisodes de podcast viennent de [waink-native-discord-presence](https://github.com/890uhjwg/waink-native-discord-presence) (MIT)
- La façon de copier le son de la radio, et de savoir si la radio d'une auto joue vraiment, a été trouvée par c4k3ss dans [GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) (MIT)
- Le fait qu'un club joue sa propre station de radio a été trouvé par [GTA-6-Custom-Radio-Station](https://github.com/kunaiss/GTA-6-Custom-Radio-Station) (GPL-3) ; aucun de son code n'est utilisé ici. Les noms de ces stations viennent des listes publiques d'[openrage](https://github.com/ragetools/openrage)
- Contient le SDK iCUE de Corsair (MIT). Icônes de [Simple Icons](https://simpleicons.org) (CC0). Les logos de Home Assistant, Philips Hue, iCUE et OpenRGB appartiennent à leurs propriétaires
- Les marques appartiennent à leurs propriétaires. Aucun lien avec elles, ni avec Rockstar Games ou Take-Two Interactive
