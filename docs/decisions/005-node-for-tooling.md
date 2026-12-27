# Node.js pour l'outillage

Décision validée le 2026-12-27, dans le cadre du ticket T-008.

## Contexte

Suivre les tickets et la documentation directement dans les fichiers Markdown est pénible. Un petit outil de visualisation est nécessaire, simple à lancer, à maintenir et à faire évoluer. Il ne fait pas partie du moteur et n'a pas ses contraintes de performance.

## Décision

L'outil est écrit en JavaScript et fonctionne avec **Node.js**, dans sa version LTS, installée avec nvs. Il affiche ses pages dans un navigateur. Sa seule dépendance est **marked**, qui convertit le Markdown en HTML. Il est rangé dans `tools/`, à l'écart du moteur et des jeux.

## Options écartées

**Obsidian** n'aurait demandé aucun développement et convient très bien à la lecture, mais il aurait fallu le configurer pour obtenir le tableau des tickets et leurs blocages, et dépendre d'une application externe. **Rust** aurait gardé un seul langage dans le dépôt, au prix d'un développement plus long pour un outil de ce type.

## Conséquences

Le dépôt contient deux langages, et travailler sur l'outil demande d'installer Node.js. Le moteur et les jeux n'en dépendent pas. L'outil suit exactement les règles de nos tickets, mais il faut le maintenir lorsqu'elles changent.

## Réévaluation

Le choix sera revu si l'outil devient trop lourd à maintenir pour le service rendu, ou s'il doit partager du code avec le moteur.
