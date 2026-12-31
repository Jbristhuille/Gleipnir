---
id: T-017
title: Interpoler les mouvements
area: engine
created: 2026-12-31
blocked_by: [T-016]
---

## Contexte

L'affichage n'est pas synchronisé avec les mises à jour. Pour éviter les saccades, le moteur indique au jeu où se situe l'image entre les deux dernières mises à jour, comme le décrit l'[architecture](../../docs/architecture.md#interpolation).

## Objectif

Fournir au dessin une valeur d'interpolation entre 0 et 1, et l'utiliser pour faire glisser un cube.

## Critères de validation

- Un cube en mouvement continu glisse sans saccade visible.
- Avec une simulation volontairement ralentie, par exemple à 5 mises à jour par seconde, le mouvement reste fluide. Ce réglage d'essai n'est pas conservé.
- Des tests vérifient la valeur transmise pour différents temps écoulés, et qu'elle reste entre 0 et 1.

## Notes

Le glissement du serpent d'une case à l'autre s'étale sur plusieurs mises à jour : il relève du jeu et sera traité dans T-022.
