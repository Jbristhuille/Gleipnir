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

## Suivi

### 2027-01-01 18:18 — Claude

Choix validés au cadrage :

- **Axes et unités** : X vers la droite, Y vers le haut, Z vers le joueur, une unité par mètre. La convention est décrite dans l'[architecture](../../docs/architecture.md#axes-et-unités).
- **Caméra** : elle vise le centre du cube, inclinée de 60°. La hauteur visible est fixe et la largeur suit les proportions de la fenêtre. Le cadrage complet du plateau relève de T-015.
- **Cube** : 1 unité de côté, une couleur provisoire par face. Un tampon de profondeur et l'élimination des faces arrière assurent le masquage.
- **Code** : calculs dans `camera.rs` et géométrie dans `cube.rs`, sans wgpu, pour être testables. Le cube et la caméra restent fixés dans le moteur jusqu'à T-015. Le shader est un fichier `.wgsl` intégré à la compilation.
- **Dépendances** : `glam` 0.34.4, et `bytemuck` 1.25.2 pour convertir les données en octets.
- **Anticrénelage** : aucun pour l'instant, à rediscuter avec le style visuel (T-025).
