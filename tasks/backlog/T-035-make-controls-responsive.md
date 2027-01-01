---
id: T-035
title: Rendre les contrôles du Snake plus réactifs
area: snake
created: 2027-01-01
blocked_by: [T-022]
---

## Contexte

Le Snake est jouable, mais les premiers essais laissent une impression de lourdeur : les virages semblent pris un peu plus tard que prévu, et le jeu n'est pas encore agréable.

Plusieurs retards s'additionnent entre l'appui et le virage à l'écran :

- **L'attente de la case** : un virage n'est pris qu'à l'arrivée dans la case suivante. À 6 cases par seconde, cela représente jusqu'à 167 ms, et 83 ms en moyenne. C'est de loin le plus long.
- **L'appui juste trop tard** : une touche pressée quelques millisecondes après le passage d'une case fait tourner une case plus loin. Le joueur a l'impression que le jeu ne l'a pas écouté.
- **Le moteur** : l'attente de la prochaine mise à jour, l'[interpolation](../../docs/architecture.md#interpolation) et les images préparées d'avance par la carte graphique ajoutent chacune jusqu'à une ou deux images, soit 17 à 33 ms.

## Objectif

Donner l'impression que le serpent répond immédiatement, sans changer les règles du jeu.

## Critères de validation

- Un virage demandé juste après le passage d'une case est encore pris dans cette case. Des tests vérifient la durée de cette tolérance.
- Un virage demandé au dernier moment devant un mur ou le corps sauve le serpent. Des tests le vérifient.
- Le serpent ne saute pas visiblement d'un endroit à l'autre quand la tolérance s'applique.
- Les virages serrés tapés rapidement restent respectés.
- Le retard propre au moteur est réduit, ou la raison de ne pas le faire est notée.
- L'humain a joué et validé la sensation de jeu.

## Notes

L'idée vient des jeux de plateforme récents, qui acceptent un saut demandé juste après avoir quitté le sol (*coyote time*) ou juste avant de le toucher (*input buffering*). Le Snake possède déjà le second, avec les virages mémorisés. Il lui manque le premier.

À cadrer :

- **La tolérance** : sa durée, en temps ou en fraction de case, et la manière de corriger un pas que les règles ont déjà effectué.
- **L'affichage** : comment la tête rejoint sa nouvelle trajectoire. La faire pivoter ou réagir dès l'appui, avant même le virage, pourrait aussi aider.
- **La vitesse de départ** : l'attente diminue quand le serpent accélère. Partir plus vite réduirait donc la lourdeur, mais rendrait le début plus difficile.
- **Les images préparées d'avance** : wgpu en autorise deux par défaut. Passer à une réduirait le retard pour tous les jeux, avec un risque de saccades à mesurer.
