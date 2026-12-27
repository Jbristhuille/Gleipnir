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

## Suivi

### 2026-12-27 20:24 — Claude

L'outil est réalisé dans `tools/viewer/` : un petit serveur local en Node.js, en lecture seule, avec `marked` pour seule dépendance. Il affiche le tableau des tickets avec leurs blocages, la page de chaque ticket et la documentation. Il se lance depuis VS Code avec un profil dédié, ou avec `npm start`.

Après les premiers essais de l'humain, l'affichage a été ajusté : couleurs de la navigation, macaron de couleur pour l'état, lien de retour dans la marge, majuscule aux catégories de la documentation et ligne de séparation entre les sections, comme dans VS Code.

Les règles des tickets et la conversion du Markdown sont couvertes par des tests automatiques. Le serveur et les pages ont été vérifiés dans un navigateur, en thème sombre uniquement.

Le fonctionnement est décrit dans la [page de l'outil](../../docs/tools/viewer.md), et le choix de Node.js dans la [décision 005](../../docs/decisions/005-node-for-tooling.md). Modifier ou déplacer un ticket depuis l'outil a été laissé de côté, à reprendre si le besoin se confirme.
