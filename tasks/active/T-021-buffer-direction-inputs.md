---
id: T-021
title: Mémoriser les changements de direction
area: snake
created: 2026-12-31
blocked_by: [T-019]
---

## Contexte

Un virage serré demande deux appuis très rapprochés, parfois dans la même case. Le comportement attendu est décrit dans les [contrôles](../../docs/games/snake.md#contrôles).

## Objectif

Mémoriser les directions demandées et les appliquer à raison d'une par case.

## Critères de validation

Des tests automatiques vérifient que :

- deux appuis rapprochés sont appliqués dans l'ordre, un par case ;
- au-delà de deux directions en attente, les appuis supplémentaires sont ignorés ;
- un demi-tour est ignoré, y compris par rapport à une direction en attente ;
- sans appui, le serpent continue tout droit.

## Notes

Cette logique reçoit des directions et non des touches : elle ne dépend pas du clavier du moteur. À cadrer : le sort d'un appui dans la direction déjà suivie, qui ne devrait pas occuper une place en mémoire.
