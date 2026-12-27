---
id: T-006
title: Formaliser la boucle de travail
area: workflow
created: 2026-12-27
blocked_by: [T-004, T-005]
---

## Contexte

Le workflow v0 décrit le cycle d'une tâche dans ses grandes lignes. Il ne précise pas comment on passe d'un besoin à des spécifications, puis à des tickets assez clairs pour être traités indépendamment. Cette boucle doit être posée avant le premier développement.

## Objectif

Décrire les étapes qui mènent d'un besoin à un travail terminé : création du ticket, spécifications, découpage, traitement de chaque ticket, vérification, validation et clôture. Pour chacune, préciser ce qui permet d'y entrer et d'en sortir, ce que Claude peut faire seul et ce qui demande une validation humaine.

## Critères de validation

La boucle a été validée par l'humain et intégrée à `docs/workflow.md`, sans contradiction avec le reste du document. Elle indique quand un ticket est prêt à être traité et comment alléger les étapes pour une petite tâche. Chaque étape reste réalisable à la main.

## Notes

La boucle s'appuie sur les dépendances entre tickets (T-004) et sur les commentaires (T-005). Le passage du périmètre du Snake (T-003) à son découpage (T-009) en sera la première mise à l'épreuve.
