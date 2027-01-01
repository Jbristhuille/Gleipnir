---
id: T-031
title: Mesurer le temps de calcul d'une image
area: engine
created: 2026-12-31
blocked_by: [T-025, T-030]
---

## Contexte

Les [principes](../../docs/principles.md#la-performance-dès-la-conception) demandent d'appuyer les optimisations sur des mesures. Le Snake complet fournit la première référence.

## Objectif

Mesurer le temps de calcul d'une image et noter le résultat.

## Critères de validation

- Le moteur permet de mesurer ce temps, sans compter l'attente de la synchronisation avec l'écran.
- Une mesure en version optimisée est notée dans la documentation, avec la configuration matérielle, la taille de la fenêtre et la longueur du serpent.
- La procédure est décrite et peut être refaite à la main.

## Notes

Il s'agit d'une référence, pas d'une optimisation. À préciser au cadrage : la part du processeur et celle de la carte graphique, et l'emplacement des résultats.
