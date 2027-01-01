---
id: T-027
title: Afficher du texte
area: engine
created: 2026-12-31
blocked_by: [T-015, T-026]
---

## Contexte

L'interface du Snake est entièrement textuelle et se superpose au plateau. La solution technique est choisie dans T-026.

## Objectif

Permettre au jeu d'afficher du texte par-dessus la scène.

## Critères de validation

- Le jeu choisit le texte, sa position, sa taille et sa couleur.
- Les accents nécessaires s'affichent, par exemple dans « GAGNÉ ».
- Le texte reste net, lisible et bien placé lorsque la fenêtre est redimensionnée.

## Notes

À préciser au cadrage : la manière de placer un texte par rapport aux bords ou au centre de la fenêtre.

## Suivi

### 2027-01-01 22:54 — Claude

Choix validés au cadrage :

- **Placement** : neuf points d'ancrage dans la fenêtre, et un décalage.
- **Taille** : en proportion du plus petit côté de la fenêtre, comme le décalage.
- **Police** : Rubik Medium, version 2.100 à graisse fixe, intégrée au moteur.
