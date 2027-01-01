---
id: T-026
title: Choisir la solution d'affichage du texte
area: engine
created: 2026-12-31
blocked_by: [T-013]
---

## Contexte

wgpu ne fournit pas d'affichage de texte. Le [périmètre du Snake](../../docs/games/snake.md#besoins-pour-le-moteur) prévoit une décision entre une solution maison et une bibliothèque.

## Objectif

Choisir la manière d'afficher du texte dans le moteur, ainsi que la police.

## Critères de validation

- Les options sont comparées sur ce qu'elles apportent, ce qu'elles imposent, leur compatibilité avec la version de wgpu utilisée et leur licence.
- Le choix est validé par l'humain et consigné dans `docs/decisions/`, référencé depuis le sommaire.
- La licence de la police permet de la distribuer dans un dépôt public.

## Notes

Le besoin est modeste : une police, une ou deux tailles, des textes courts avec accents. Si une police est ajoutée au dépôt, les [conventions](../../docs/conventions.md#licence) demandent de définir d'abord la licence des assets.
