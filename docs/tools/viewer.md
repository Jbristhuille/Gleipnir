# Outil de visualisation

Cet outil affiche la documentation et les tickets dans un navigateur. Il répond à une difficulté concrète : suivre l'avancement du projet en ouvrant les fichiers Markdown un par un est pénible.

Il fonctionne en lecture seule. Les fichiers restent la seule source de vérité, et tout peut se faire sans lui, avec un éditeur de texte.

## Ce qu'il affiche

Le **tableau des tickets** est la page d'accueil. Il répartit les tickets entre backlog, en cours et terminé. Chaque ticket du backlog y est indiqué comme prêt ou comme bloqué, avec les tickets qu'il attend encore.

La **page d'un ticket** montre son contenu et son suivi, les tickets qui le bloquent et ceux qu'il bloque. Cette seconde information n'est écrite dans aucun fichier : l'outil la déduit des autres tickets.

La **documentation** se parcourt avec un menu. Les liens entre pages fonctionnent, et un identifiant de ticket cité dans un texte devient un lien.

L'outil signale aussi les incohérences : un ticket bloquant qui n'existe pas, une dépendance circulaire, un identifiant en double, un champ `blocked_by` absent ou illisible, un lien vers un fichier introuvable.

## Installation

L'outil utilise la version de Node.js indiquée dans `tools/.node-version`, installée avec nvs. À faire une seule fois, depuis le dossier `tools/viewer/` : `nvs add 26.15.1`, `nvs use 26.15.1`, puis `npm install`.

Lors d'un changement de version, il faut modifier à la fois `tools/.node-version` et `.vscode/launch.json`.

## Lancement

Dans VS Code, ouvrir l'onglet « Exécuter et déboguer », choisir le profil « Viewer (docs & tickets) » et le lancer. VS Code utilise de lui-même la bonne version de Node, et la page s'ouvre dans le navigateur.

En ligne de commande, `npm start` depuis `tools/viewer/` donne le même résultat, à l'adresse http://127.0.0.1:4680. La variable d'environnement `PORT` permet de changer de port. L'outil n'est accessible que depuis la machine qui le lance.

Les fichiers sont relus à chaque affichage : après une modification, il suffit de recharger la page.

## Faire évoluer l'outil

Le code est en JavaScript, sans framework ni étape de compilation. La lecture des fichiers, les règles des tickets, la conversion du Markdown et les pages affichées sont séparées dans `tools/viewer/src/`. Les tests se lancent avec `npm test`.

Si le format des tickets change dans le [workflow](../workflow.md#les-tickets), l'outil doit être adapté en même temps.
