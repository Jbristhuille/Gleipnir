---
id: T-020
title: Programmer la nourriture, le score et la victoire
area: snake
created: 2026-12-31
blocked_by: [T-019]
---

## Contexte

Le serpent sait se déplacer et perdre. Il lui manque ce qui fait progresser la partie, décrit dans les [règles](../../docs/games/snake.md#règles) et dans la partie sur le [déplacement](../../docs/games/snake.md#plateau-et-déplacement).

## Objectif

Ajouter la nourriture et ses effets, jusqu'à la victoire.

## Critères de validation

Des tests automatiques vérifient que :

- une seule nourriture est présente, toujours sur une case libre ;
- la manger rapporte un point, allonge le serpent d'une case et fait apparaître la suivante ;
- la vitesse part d'environ 6 cases par seconde, augmente à chaque nourriture et ne dépasse pas environ 12 ;
- la partie est gagnée lorsque le serpent occupe toute la grille ;
- l'exception de la queue reste correcte lorsque le serpent grandit.

## Notes

Les tests doivent donner le même résultat à chaque exécution, donc maîtriser le hasard. À cadrer : la source de hasard (bibliothèque ou petit générateur maison), la progression de la vitesse et le moment exact où le corps s'allonge.

## Suivi

### 2027-01-01 19:21 — Claude

Choix validés au cadrage :

- **Hasard** : la bibliothèque `fastrand` 2.5.0, dans le Snake seulement. Une graine rend les tests reproductibles.
- **Nourriture** : tirée parmi la liste des cases libres.
- **Croissance** : immédiate. Quand la tête entre sur la nourriture, la queue reste en place pendant ce pas.
- **Score** : déduit de la longueur du serpent, sans être stocké.
- **Vitesse** : 6 cases par seconde, plus 0,2 par nourriture, plafonnée à 12. À ajuster en jouant, dans T-022.
- **Victoire** : état `Won`, lorsque le serpent occupe toute la grille.
