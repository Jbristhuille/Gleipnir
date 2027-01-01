# Rétrospective : Snake

Menée le 2027-01-02, après la sortie de `snake-v1.0`. Le jeu est décrit dans [sa page](../games/snake.md).

## Bilan

Le Snake est terminé, jouable de l'accueil à la fin de partie, et peut être partagé en un seul fichier. Entre le 24 décembre et le 2 janvier, il a demandé 32 tickets et 143 commits, outils et documentation compris. Il laisse au moteur ses premières briques : fenêtre, boucle de jeu, clavier, cubes, texte et mesure du temps de calcul.

Aboutir aussi vite à un vrai jeu a été la bonne surprise de ce projet, et le résultat a impressionné l'humain.

## Ce qui a été appris

- **Rust et le moteur** : l'humain s'est un peu familiarisé avec la syntaxe de Rust, et la logique du moteur lui plaît.
- **Les sensations de jeu se règlent en jouant** : aucun test n'aurait signalé la lourdeur des premiers contrôles. Ce sont les essais qui ont mené à la tolérance des virages tardifs et à un départ plus rapide.
- **Partager un programme Windows** : un jeu non signé déclenche un avertissement, et même une signature payante ne l'évite pas pour quelques testeurs.

## Ce qui a bien fonctionné

- **Les petits tickets**, chacun avec un résultat visible ou testable. Tous étaient pertinents, même si tous n'avaient pas besoin d'un cadrage.
- **Les commits courts et successifs**, validés au fur et à mesure, et la clôture des tickets sur un simple accord.
- **Les essais à la main** par l'humain. Ils prennent peu de temps et gardent une vue d'ensemble sur le jeu. Un robot qui jouerait à sa place serait disproportionné.
- **Les règles séparées de l'affichage** : la victoire ou un virage de dernière instant se testent sans fenêtre.

## Frictions

- **Beaucoup de documentation au départ**. C'était lourd, mais jugé plutôt pertinent après coup. Le prochain jeu partira de cette base.

## Ce qui change

- Le fonctionnement par tickets est conservé. Seule l'ouverture est simplifiée : elle ne demande plus de validation. Le [workflow](../workflow.md) est mis à jour.

## Choix techniques

La [décision sur wgpu](../decisions/002-wgpu-as-graphics-api.md) demande de reposer la question à chaque rétrospective. Rien ne justifie d'en changer : le Snake utilise environ 1 % du temps disponible par image, d'après la [mesure de référence](../performance.md#références).

## Pour la suite

L'objectif du prochain jeu est d'itérer plus vite, avec plus d'automatisation et des outils qui facilitent la revue et le suivi. Ces tickets du backlog y contribuent :

- **T-037**, le processus de QA, pour clarifier qui vérifie quoi. Les essais à la main en restent la base.
- **T-036**, le rapport de performance.
- **T-010**, les commits dans l'outil de visualisation, pour suivre et relire le travail d'un ticket.
- **T-007**, les skills de Claude, pour les procédures répétées.

Les prochains jeux se partageront aussi sous forme de zip. La commande accepte déjà n'importe quel jeu, mais les profils VS Code sont propres au Snake. Il faudra les généraliser, ou prévoir un petit outil, pour ne pas tout recréer à chaque fois. Ce n'est pas un problème tant qu'il n'y a qu'un jeu.
