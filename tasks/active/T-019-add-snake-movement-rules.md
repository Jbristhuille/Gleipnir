---
id: T-019
title: Programmer le déplacement et les collisions
area: snake
created: 2026-12-31
blocked_by: [T-011]
---

## Contexte

Les [règles du Snake](../../docs/games/snake.md#règles) s'appliquent case par case et doivent pouvoir être testées sans ouvrir de fenêtre. Ce ticket en pose la base, indépendamment du rendu.

## Objectif

Faire avancer le serpent d'une case à la fois sur la grille, et détecter la défaite.

## Critères de validation

Des tests automatiques vérifient que :

- le serpent commence près du centre d'une grille de 16 × 16, long de trois cases et tourné vers la droite ;
- il avance d'une case dans la direction demandée, et son corps suit ;
- sortir du plateau, par chacun des quatre bords, fait perdre la partie ;
- toucher le corps fait perdre la partie ;
- entrer dans la case que la queue libère au même moment est permis ;
- une partie perdue n'avance plus.

## Notes

Ce code appartient au jeu et ne dépend ni de la fenêtre ni du rendu. Conformément à la [décision sur Rust](../../docs/decisions/001-rust-as-engine-language.md#conséquences), les données sont rangées dans des tableaux.
