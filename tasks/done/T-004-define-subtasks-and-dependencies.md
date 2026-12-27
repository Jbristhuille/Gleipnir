---
id: T-004
title: Mettre en place les sous-tâches et les dépendances bloquantes
area: workflow
created: 2026-12-27
blocked_by: []
---

## Contexte

Les tickets sont aujourd'hui indépendants les uns des autres : rien n'indique qu'une tâche fait partie d'un ensemble plus large, ni qu'elle doit attendre la fin d'une autre. Le workflow prévoyait d'ajouter ces informations lorsque le besoin se présenterait. C'est le cas avec le découpage à venir du Snake, qui produira plusieurs tickets liés entre eux.

## Objectif

Définir comment un ticket se rattache à une tâche parente et comment il déclare les tickets qui le bloquent. Il faut notamment décider où ces liens sont écrits, si une sous-tâche est un ticket à part entière ou une simple liste dans son parent, et à quelles conditions un ticket peut être démarré ou un parent terminé.

## Critères de validation

Les règles ont été validées par l'humain et décrites dans `docs/workflow.md`, et le modèle de ticket est à jour. Les tickets du backlog et des tâches actives déclarent leurs liens dans ce format. En lisant un ticket, on sait sans ambiguïté s'il peut être commencé et, sinon, ce qui le bloque.

## Notes

Le format doit rester facile à écrire à la main et à lire par un outil, puisque la visualisation (T-008) s'appuiera dessus. Désigner les tickets par leur identifiant plutôt que par leur chemin évite de casser les liens lorsqu'un fichier change de dossier.

La discussion a conduit à un champ unique, `blocked_by`, sans notion distincte de sous-tâche ou de parent. Les règles et leurs raisons sont décrites dans le [workflow](../../docs/workflow.md#dépendances-entre-tickets).
