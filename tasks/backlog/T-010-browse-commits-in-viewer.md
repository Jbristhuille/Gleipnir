---
id: T-010
title: Consulter les commits dans l'outil de visualisation
area: tools
created: 2026-12-27
blocked_by: []
---

## Contexte

Les commits citent le ticket auquel ils se rattachent, mais ce lien ne se consulte qu'avec Git. L'[outil de visualisation](../../docs/tools/viewer.md) montre les tickets sans l'historique du travail réalisé.

Ce sujet n'est pas urgent. Il est à traiter plus tard, si le besoin est encore pertinent à ce moment-là.

## Objectif

Pouvoir consulter la liste des commits dans l'outil de visualisation, avec un lien vers le ticket cité par chacun.

## Critères de validation

La liste des commits est accessible depuis la navigation de l'outil. Chaque commit qui cite un ticket existant propose un lien vers sa page, et ceux qui n'en citent aucun s'affichent normalement.

## Notes

Avant tout, vérifier que le besoin est toujours d'actualité. Restent ensuite à cadrer : les informations affichées pour chaque commit, le nombre de commits à montrer, et l'intérêt d'afficher aussi les commits liés sur la page de chaque ticket.
