---
id: T-002
title: Définir l'architecture initiale
area: engine
created: 2026-12-24
---

## Contexte

La pile technique est choisie (voir les [décisions](../../docs/README.md#décisions)). Avant d'écrire le premier code, quelques choix d'architecture méritent d'être posés, car ils seraient coûteux à changer ensuite.

## Objectif

Définir l'organisation du dépôt, la frontière entre le moteur et les jeux, et le fonctionnement de la boucle de jeu.

## Critères de validation

Les trois points ont été discutés un par un, validés par l'humain et décrits dans `docs/architecture.md`, référencé depuis le sommaire de la documentation.

## Notes

Le reste de l'architecture (organisation des objets, ressources, éclairage, audio, physique) est volontairement laissé de côté : il sera défini lorsque les jeux en auront besoin.
