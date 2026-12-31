---
id: T-014
title: Afficher un cube avec la caméra orthographique
area: engine
created: 2026-12-31
blocked_by: [T-013]
---

## Contexte

Le cube est la première géométrie dont le Snake a besoin. L'afficher met en place la chaîne de rendu : données envoyées à la carte graphique, shader, caméra et profondeur. L'angle de vue est décrit dans le [périmètre du Snake](../../docs/games/snake.md#caméra).

## Objectif

Afficher un cube en 3D, vu par une caméra orthographique inclinée d'environ 60° au-dessus de l'horizon.

## Critères de validation

- Un cube est visible au centre de la fenêtre, vu de face et du dessus.
- Ses faces se masquent correctement, sans face arrière visible par-dessus une autre.
- Il n'est pas déformé lorsque la fenêtre change de proportions.
- Les calculs de caméra s'appuient sur [glam](../../docs/decisions/004-glam-for-math.md) et sont couverts par un test.

## Notes

Sans lumière, les faces d'une même couleur se confondraient : une couleur provisoire par face permet de contrôler le résultat, jusqu'à T-024. À cadrer : les conventions d'axes et d'unités, à consigner dans l'architecture car tous les jeux en dépendront.
