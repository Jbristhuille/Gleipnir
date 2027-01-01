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

## Suivi

### 2027-01-01 18:51 — Claude

Le cadrage change la répartition prévue par ce ticket : c'est le **moteur** qui interpole, et non le jeu. Chaque jeu n'a ainsi pas à garder deux positions pour tout ce qui bouge. Le reste des critères est inchangé.

Choix validés :

- **Scènes** : le jeu décrit sa scène après chaque mise à jour. Le moteur garde les deux dernières et affiche une scène intermédiaire.
- **Objets suivis** : un objet mobile porte un identifiant, `id`, unique dans la scène. Sa position et sa taille sont interpolées, pas sa couleur. Un objet sans identifiant, ou qui vient d'apparaître, s'affiche tel quel.
- **Caméra** : elle est interpolée aussi.
- **Code** : `interpolation.rs`, sans winit ni wgpu. L'horloge fournit la valeur entre 0 et 1.
- **Documentation** : l'[architecture](../../docs/architecture.md#interpolation) est mise à jour en conséquence.

### 2027-01-01 18:55 — Claude

Les identifiants ne sont plus choisis par le jeu : il en demande un au moteur avec `ObjectId::unique()`. Le moteur utilise un compteur, plus simple qu'un UUID et sans risque de doublon, car un identifiant n'a besoin d'être unique que pendant que le jeu tourne.
