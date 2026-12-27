---
id: T-007
title: Poser les bases d'un système de skills pour Claude
area: workflow
created: 2026-12-27
---

## Contexte

Certaines procédures vont se répéter d'une session à l'autre : créer un ticket, le clôturer, préparer un commit. Un skill permet de les décrire une fois et de ne les charger que lorsqu'elles servent, plutôt que de les réexpliquer ou d'alourdir les instructions permanentes. Le projet n'en contient aucun et n'a pas de règle à leur sujet.

## Objectif

Définir la place des skills dans le projet et leur gestion dans le workflow : quand en créer un, où le ranger, comment le documenter, quand le charger, le réutiliser, le mettre à jour ou le supprimer. Préciser aussi ce qui relève d'un skill et ce qui relève de la documentation.

## Critères de validation

Les règles ont été validées par l'humain et sont décrites dans la documentation, référencées depuis le workflow. Un premier skill, tiré d'une procédure réellement répétée, a été créé selon ces règles et utilisé avec succès.

## Notes

La documentation reste la source de vérité : un skill devrait y renvoyer plutôt que la recopier. Selon le principe « AI-first, Human-capable », toute procédure confiée à un skill doit rester réalisable sans Claude. Il est préférable de traiter cette tâche après la boucle de travail (T-006), qui fera apparaître les procédures à couvrir.
