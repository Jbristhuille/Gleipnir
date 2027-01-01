---
id: T-013
title: Initialiser wgpu et afficher un fond uni
area: engine
created: 2026-12-31
blocked_by: [T-012]
---

## Contexte

Avant de dessiner quoi que ce soit, le moteur doit accéder à la carte graphique et présenter une image dans la fenêtre. Il utilise pour cela [wgpu](../../docs/decisions/002-wgpu-as-graphics-api.md).

## Objectif

Remplir la fenêtre d'une couleur unie dessinée par la carte graphique.

## Critères de validation

- La fenêtre affiche un fond sombre uni.
- Le fond remplit toujours la fenêtre après un redimensionnement, une réduction et une restauration, sans erreur wgpu.
- Si aucune carte graphique compatible n'est disponible, le programme s'arrête avec un message compréhensible.
- wgpu est cantonné au module de rendu, n'apparaît pas dans l'interface publique du moteur et ne figure pas dans les dépendances du jeu.

## Notes

À cadrer : la synchronisation avec l'écran et le partage de la fenêtre entre les modules de fenêtrage et de rendu.
