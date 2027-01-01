---
id: T-037
title: Définir un plan de validation léger
area: workflow
created: 2027-01-01
blocked_by: [T-032]
---

## Contexte

Les tests automatiques couvrent les règles des jeux et le moteur. C'est une bonne pratique acquise, à maintenir, et ce n'est pas le sujet de ce ticket.

L'humain valide ensuite chaque changement en jouant. Pour le Snake, ces essais suivaient une liste différente à chaque ticket et portaient surtout sur les cas nominaux. Rien n'aide à penser aux cas limites, ni à vérifier qu'une fonctionnalité plus ancienne marche toujours.

Un studio s'appuie pour cela sur un plan de validation. Il en faut ici un équivalent, à la mesure d'une personne seule.

## Objectif

Mettre en place un processus léger qui guide la validation par l'humain : fonctionnalités, cas limites et non-régression.

## Critères de validation

- Le [workflow](../../docs/workflow.md) indique quand valider, quoi vérifier, et que faire d'un problème trouvé.
- Le Snake a son plan de validation, qui couvre ses fonctionnalités, ses cas limites et les points à revérifier après un changement du moteur.
- Le plan a été suivi une fois en entier sur le Snake, et l'humain juge l'effort acceptable.
- Ajouter un cas au plan, par exemple après un bug, prend moins d'une minute.

## Notes

La [rétrospective du Snake](../../docs/retrospectives/snake.md) a tranché un point : l'humain teste à la main, car c'est rapide et cela garde une vue d'ensemble. Pas de robot qui joue ou qui vérifie l'affichage à sa place.

À préciser au cadrage :

- **L'emplacement et la forme** : une page Markdown par jeu, par exemple, avec des cas d'une ligne.
- **La portée** : tout vérifier à chaque ticket serait trop lourd. Distinguer ce qui concerne le changement, un court passage de non-régression, et le plan complet avant un tag.
- **La trace** : garder ou non le résultat d'une validation, et où.
- **Les situations rares**, comme la victoire : un moyen simple de les atteindre sans jouer une partie entière.

Exemples de cas limites pour le Snake : redimensionner ou réduire la fenêtre en pleine partie, changer de fenêtre, presser plusieurs touches à la fois, tourner au dernier moment contre un mur, relancer plusieurs parties de suite.
