---
id: T-008
title: Poser les bases de l'outil de visualisation de la documentation et des tickets
area: tools
created: 2026-12-27
blocked_by: [T-004, T-005]
---

## Contexte

La documentation et les tickets sont des fichiers Markdown dispersés dans plusieurs dossiers. Ils se lisent un par un dans un éditeur, sans vue d'ensemble de l'avancement ni navigation confortable. Le besoin grandira avec le nombre de tickets et les liens entre eux.

## Objectif

Définir le périmètre d'une première version, choisir sa technologie, puis réaliser un outil local qui permet de parcourir la documentation et de voir les tickets selon leur état. Il doit être simple à lancer, à maintenir et à faire évoluer.

## Critères de validation

Le périmètre et la technologie ont été validés par l'humain avant l'implémentation, et le choix est consigné dans les décisions s'il est structurant. L'outil se lance avec une seule commande, documentée. Il affiche les pages de `docs/` avec des liens fonctionnels, les tickets répartis par état, et le contenu de chacun, y compris ses dépendances et ses commentaires. Une modification des fichiers est visible sans étape manuelle autre qu'un rechargement.

## Notes

Les fichiers Markdown restent la seule source de vérité : l'outil ne possède aucune donnée propre, et le projet doit rester utilisable sans lui. Une première version en lecture seule semble suffisante. L'outil s'appuie sur les formats définis par T-004 et T-005. Des outils existants sont à comparer avant d'en écrire un.

L'emplacement de l'outil dans le dépôt est à décider, l'architecture actuelle n'en prévoyant pas. Cette tâche ne bloque pas le développement du Snake.
