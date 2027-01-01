---
id: T-025
title: Appliquer le style visuel
area: snake
created: 2026-12-31
blocked_by: [T-022]
---

## Contexte

Le Snake est jouable et son apparence en cubes convient. Il reste à la finir : rien n'indique aujourd'hui que les bords du plateau sont mortels.

## Objectif

Donner au jeu l'apparence décrite dans le [style visuel](../../docs/games/snake.md#style-visuel).

## Critères de validation

- Une bordure en relief entoure le plateau, et reste entièrement visible quelles que soient les dimensions de la fenêtre.
- Les couleurs et les proportions du serpent, de la nourriture, du plateau et du fond sont définitives.
- L'ensemble reste lisible en jouant, et l'humain a validé le rendu.

## Notes

La bordure se fait avec des cubes étirés, sans rien ajouter au moteur. Le plateau évite aujourd'hui une fine ligne sombre entre deux rangées en dessinant les plus proches d'abord : à vérifier de nouveau avec la bordure.

## Suivi

### 2027-01-01 19:52 — Claude

Choix validés au cadrage :

- **Bordure** : quatre murets d'une demi-case d'épaisseur et de 0,4 case de haut, pour ne pas cacher la rangée la plus proche. Gris-bleu clair plutôt que rouge, qui rivaliserait avec la nourriture.
- **Serpent, nourriture et plateau** : couleurs et proportions actuelles conservées.
- **Fond** : choisi par le jeu, avec un champ `background` de la scène. C'est le seul ajout au moteur.
