# Architecture

Ce document décrit l'architecture du moteur et la manière dont les jeux s'y rattachent. Il se limite volontairement aux choix qui seraient coûteux à changer plus tard, et grandira avec les besoins des jeux. Les bibliothèques utilisées et les raisons de leur choix sont décrites dans les [décisions](README.md#décisions).

## Organisation du dépôt

Le moteur et les jeux vivent dans le même dépôt, réunis par un workspace Cargo.

```
Gleipnir/
├── Cargo.toml        # déclare le workspace
├── Cargo.lock        # versions exactes des dépendances, versionné
├── engine/           # le moteur, une bibliothèque
├── games/
│   └── snake/        # un jeu, un programme qui utilise le moteur
├── docs/
├── tools/            # outils de développement, indépendants du moteur
└── tasks/
```

Le moteur forme une seule bibliothèque, organisée en modules. Il ne sera découpé en plusieurs bibliothèques que si sa taille ou son temps de compilation le justifie.

Le dossier `tools/` contient les outils qui accompagnent le développement, comme l'[outil de visualisation](tools/viewer.md). Ils ne font pas partie du workspace Cargo, et ni le moteur ni les jeux n'en dépendent.

Les jeux dépendent du moteur, jamais l'inverse. Ils ne déclarent ni wgpu ni winit dans leurs dépendances, et le moteur ne les expose pas dans son interface publique : le compilateur empêche ainsi un jeu de les utiliser par mégarde.

### Les jeux terminés

Pendant son développement, un jeu utilise le moteur dans l'état où il se trouve dans le dépôt. Lorsqu'il est terminé, un tag Git, par exemple `snake-v1.0`, fige ensemble le jeu, le moteur et les versions de leurs dépendances.

Si le moteur évolue ensuite au point de casser ce jeu, on l'adapte lorsque c'est rapide, car il continue alors de servir de test au moteur. Sinon, on le retire de la branche principale, et il reste disponible depuis son tag. On évite ainsi de maintenir plusieurs versions du moteur côte à côte.

## Frontière entre le moteur et le jeu

Le moteur possède la boucle principale et appelle le jeu au bon moment. Il attend de lui trois choses : préparer la partie, la faire avancer (la mise à jour) et décrire ce qu'il faut afficher (le dessin).

Le moteur prend en charge la fenêtre, le temps, la lecture des entrées et le rendu. Le jeu décide des règles, du sens donné aux touches, des objets à afficher et de la position de la caméra. Le moteur ne contient aucune notion propre à un jeu particulier.

La mise à jour ne dessine rien, et le dessin ne modifie pas l'état du jeu. Cette séparation permet notamment de tester les règles d'un jeu sans ouvrir de fenêtre.

### Décrire l'image

Après chaque mise à jour, le jeu donne la liste complète des objets à afficher, avec leur forme, leur position, leur taille et leur couleur. La forme est choisie parmi celles que le moteur connaît, aujourd'hui le cube seulement : le jeu ne transmet pas la géométrie elle-même, qui reste en mémoire sur la carte graphique.

Le moteur ne conserve donc pas de scène que le jeu devrait tenir à jour, ce qui évite d'avoir deux versions du même état et de les voir diverger. Cette approche convient à quelques centaines d'objets. Pour un monde contenant des dizaines de milliers d'éléments immobiles, une scène persistante pourra la compléter, lorsqu'un jeu en aura besoin.

### Superposer du texte

Le jeu ajoute ses textes à la même scène. Ils s'affichent toujours par-dessus les objets, et changent sans transition : ils ne sont pas interpolés.

Un texte tient sur une ligne et s'accroche à l'un des neuf **points d'ancrage** de la fenêtre : ses coins, le milieu de ses bords et son centre. C'est le même point du texte qui s'y place. Un texte ancré en haut à droite se termine donc dans ce coin, quelle que soit sa longueur. Un décalage permet ensuite de l'écarter du bord, avec X vers la droite et Y vers le haut.

La taille et le décalage sont des fractions du plus petit côté de la fenêtre. Le texte grandit ainsi avec elle, et une ligne qui tient dans une fenêtre carrée tient dans toutes les autres. En contrepartie, un petit texte devient difficile à lire dans une très petite fenêtre.

La police est intégrée au moteur et commune à tous les textes. Ce choix est expliqué dans une [décision](decisions/006-fontdue-for-text.md).

## Axes et unités

Le moteur et tous les jeux partagent le même repère :

| Axe | Direction |
|---|---|
| X | Vers la droite |
| Y | Vers le haut |
| Z | Vers le joueur : ce qui s'éloigne de lui va vers −Z |

Ces directions sont celles d'une caméra placée face à la scène. Il s'agit d'un repère « main droite », identique à celui du format glTF, ce qui évitera de convertir les modèles importés sous cette forme.

Une unité représente un mètre. Un jeu sans échelle réelle peut s'en écarter : dans le Snake, une unité correspond à une case, et le plateau est posé à plat sur les axes X et Z.

## Boucle de jeu

La simulation avance à **pas fixe** : le jeu est mis à jour 60 fois par seconde de temps simulé, quelle que soit la fréquence d'affichage. Le moteur mesure le temps écoulé, puis effectue autant de mises à jour que nécessaire, parfois aucune, avant de dessiner une image. Les règles avancent ainsi au même rythme sur toutes les machines, et la physique des futurs jeux reposera sur une base stable.

L'alternative, un pas variable corrigé par le temps écoulé, approche courante dans Unity, suffirait au Snake. Elle laisse cependant subsister des écarts dans les accélérations et les collisions, et rend les bugs plus difficiles à reproduire.

Après un long blocage, le rattrapage est limité : le moteur abandonne une partie du retard plutôt que d'enchaîner des centaines de mises à jour. Une touche pressée entre deux mises à jour est transmise à la suivante, une seule fois.

### Interpolation

L'affichage n'étant pas synchronisé avec les mises à jour, dessiner directement le dernier état connu rendrait les mouvements saccadés. Le moteur garde donc les deux dernières scènes décrites par le jeu, et affiche à chaque image un état intermédiaire. Le jeu n'a pas à s'en occuper.

Pour relier un objet d'une scène à la suivante, le moteur s'appuie sur un **identifiant** unique. Le jeu en demande un au moteur pour chaque chose qui bouge, lors de sa création, et le conserve avec elle. La position et la taille de ces objets sont interpolées, ainsi que la caméra. Un objet sans identifiant, ou absent de la scène précédente, s'affiche directement à sa place. Un objet qui doit sauter d'un endroit à un autre en reçoit donc un nouveau.

Le moteur ne retient ces deux scènes que pour les comparer : le jeu décrit toujours tout, et n'a rien à tenir à jour de son côté.

En contrepartie, l'affichage a jusqu'à une mise à jour de retard sur la simulation, soit environ 17 ms.

## Clavier

Le moteur transmet au jeu les touches pressées, et le jeu décide de leur effet, y compris pour quitter.

Les touches sont repérées par leur **position** et non par le caractère qu'elles produisent : des contrôles pensés pour une disposition de clavier restent ainsi sous les mêmes doigts sur une autre. Leurs noms suivent la norme W3C [UI Events code](https://www.w3.org/TR/uievents-code/), également utilisée par les navigateurs web. Elle évite d'inventer nos propres noms et couvre déjà toutes les touches dont un jeu pourrait avoir besoin.

Cette norme prend le clavier américain comme référence. Un code ne correspond donc pas toujours à la lettre imprimée sur la touche :

| Code | Clavier QWERTY | Clavier AZERTY |
|---|---|---|
| `KeyW` | W | Z |
| `KeyA` | A | Q |
| `KeyS` | S | S |
| `KeyD` | D | D |

Ces codes ne conviennent pas à la saisie de texte, qui dépend au contraire du caractère produit.

Maintenir une touche compte pour un seul appui : les répétitions envoyées par le système sont ignorées, car leur rythme dépend des réglages de chacun.

## Perte du focus

Le moteur signale au jeu que le joueur a quitté la fenêtre pour une autre, une seule fois, lors de la mise à jour suivante. C'est le jeu qui décide d'en faire une pause : la simulation, elle, continue. Seule une fenêtre réduite arrête les mises à jour. Le signal attend alors sa réouverture.
