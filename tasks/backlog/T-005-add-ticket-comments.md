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
