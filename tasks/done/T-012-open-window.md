---
id: T-012
title: Ouvrir une fenêtre redimensionnable
area: engine
created: 2026-12-31
blocked_by: [T-011]
---

## Contexte

Le moteur possède la fenêtre et la boucle principale. Le fenêtrage repose sur [winit](../../docs/decisions/003-winit-for-windowing.md), qui pilote cette boucle et appelle notre code à chaque événement.

## Objectif

Ouvrir la fenêtre du Snake depuis le moteur.

## Critères de validation

- `cargo run -p snake` ouvre une fenêtre dont le titre est fourni par le jeu.
- La fenêtre se redimensionne, se réduit et se restaure sans erreur.
- La fermer termine le programme proprement.
- winit est cantonné à un seul module du moteur, n'apparaît pas dans son interface publique et ne figure pas dans les dépendances du jeu.

## Notes

Le contenu de la fenêtre n'a pas d'importance à ce stade. À cadrer : la taille initiale et la version de winit, à choisir compatible avec celle de wgpu utilisée par T-013.

## Suivi

### 2027-01-01 17:57 — Claude

Choix validés au cadrage :

- **winit 0.30.13**, dernière version stable, la 0.31 étant encore en bêta. Comme wgpu 31, elle utilise `raw-window-handle` 0.6.
- **Taille initiale** : 1280 × 720 pixels logiques, fournie par le jeu avec le titre.
- **Interface publique** : `engine::run` et `engine::WindowConfig`, sans aucun type de winit, y compris dans les erreurs. Le branchement du jeu (mise à jour, dessin) attend les tickets qui en ont besoin.
