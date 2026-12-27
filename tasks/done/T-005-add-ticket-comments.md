---
id: T-005
title: Mettre en place les commentaires de ticket
area: workflow
created: 2026-12-27
blocked_by: []
---

## Contexte

Un ticket décrit ce qu'il faut faire, mais ne garde aucune trace de ce qui s'est passé pendant sa réalisation. Lorsqu'un travail s'étale sur plusieurs sessions, l'humain comme Claude doivent reconstituer l'avancement à partir de l'historique Git, qui ne dit rien des blocages ni des pistes abandonnées.

## Objectif

Définir un système de commentaires propre à chaque ticket, qui consigne les réalisations, le reste à faire, les blocages et les décisions. Il faut choisir leur emplacement (dans le ticket ou dans un fichier voisin), leur format, et les moments où un commentaire est attendu.

## Critères de validation

Le système a été validé par l'humain et décrit dans `docs/workflow.md`, et le modèle de ticket est adapté si nécessaire. Il a été essayé sur au moins un ticket réel : sa seule lecture permet de reprendre le travail dans une nouvelle session.

## Notes

Les commentaires racontent le déroulement d'une tâche. Une connaissance durable reste à reporter dans la documentation, comme le prévoit déjà le workflow. Le dépôt étant public, les commentaires le sont aussi.

## Suivi

### 2026-12-27 19:57 — Claude

Choix faits avec l'humain :

- Les commentaires sont écrits directement dans le ticket, dans une section « Suivi » placée à la fin, pour tout lire au même endroit.
- Chacun porte la date, l'heure locale et l'auteur. On ajoute à la suite sans réécrire les précédents, afin de garder une trace fiable.
- Le contenu est libre et court. L'usage reste souple pour l'instant : un commentaire est écrit à la demande de l'humain, surtout pour résumer ce qui a été fait ou signaler un blocage. Aucun moment n'est imposé.

Reste à faire : décrire ce fonctionnement dans `docs/workflow.md`, puis vérifier si le modèle de ticket doit être adapté.

### 2026-12-27 20:00 — Claude

Fonctionnement décrit dans `docs/workflow.md`. Le modèle de ticket reste inchangé : la section « Suivi » est créée au premier commentaire. La reprise dans une nouvelle session reste à éprouver à l'usage.
