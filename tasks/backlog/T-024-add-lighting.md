---
id: T-024
title: Ajouter les lumières
area: engine
created: 2026-12-31
blocked_by: [T-023]
---

## Contexte

Les surfaces ont une couleur unie, et le moteur se contente d'assombrir les côtés des cubes. Une sphère ainsi affichée ressemblerait à un simple disque. Le Snake se passe finalement de lumières : ce ticket attend qu'un prochain jeu en ait besoin.

## Objectif

Nuancer les surfaces selon leur orientation par rapport à la lumière.

## Critères de validation

- Le volume des sphères et les faces des cubes se distinguent nettement.
- Aucune surface visible n'est complètement noire.
- La direction et l'intensité des lumières sont choisies par le jeu.

## Notes

Sans ombres portées. Les couleurs provisoires par face de T-014 disparaissent, si elles sont encore présentes.
