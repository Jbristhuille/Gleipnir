# Workflow

Ce document décrit la manière dont le travail est organisé et mené sur Gleipnir, par l'humain comme par Claude. Il s'agit d'une **version 0** : volontairement minimale, entièrement manuelle et destinée à évoluer à partir des difficultés réellement rencontrées. Aucun outil n'est nécessaire pour l'appliquer, un éditeur de texte et Git suffisent.

## Le cycle d'une tâche

Tout commence par un **besoin concret**, le plus souvent issu d'un jeu en cours : une fonctionnalité qui manque au moteur, un défaut à corriger, une mesure à réaliser, une amélioration de la documentation ou de la méthode. Ce besoin est consigné dans un ticket, rangé dans le backlog.

Lorsqu'on décide de traiter un ticket, on vérifie qu'aucun autre ne le [bloque](#dépendances-entre-tickets), puis il passe dans les tâches actives. Avant de se lancer, on s'assure que l'objectif et les critères de validation sont clairs ; si la tâche implique une décision structurante (choix d'une bibliothèque, changement d'architecture), cette décision est discutée et validée par l'humain avant l'implémentation. On évite d'avoir plus d'une ou deux tâches actives à la fois, pour garder le travail lisible.

La réalisation se fait avec Claude ou à la main, par petits commits atomiques. Chaque commit fait référence au ticket concerné, selon le format décrit dans les [conventions](conventions.md), ce qui permet de retrouver tout l'historique d'une tâche avec `git log --grep T-001`.

Une fois le travail terminé, on vérifie les critères de validation : tests, mesures ou observation directe du résultat selon les cas. Les connaissances durables produites pendant la tâche (une décision, une règle, un fonctionnement à connaître) sont reportées dans la documentation, car le ticket n'a pas vocation à rester la référence. Le ticket est enfin déplacé dans les tâches terminées.

## Proportionner l'effort

Toutes les modifications ne méritent pas un ticket. Une correction de faute de frappe, un ajustement mineur ou une modification évidente peuvent être faits directement, avec un simple commit. Un ticket devient utile dès qu'il y a un objectif à préciser, une décision à prendre, des critères de réussite à vérifier ou un travail qui s'étale sur plusieurs sessions.

## Les rôles de l'humain et de Claude

Claude peut proposer des tâches, rédiger les tickets, implémenter, tester et mettre à jour la documentation. L'humain reste décisionnaire : il valide les décisions importantes et chaque commit avant sa création, et se charge lui-même de pousser vers GitHub.

Le workflow est conçu pour que l'humain puisse tout faire seul : chaque étape repose sur des fichiers texte et des commandes Git ordinaires.

## Les tickets

### Emplacement et états

Les tickets sont des fichiers Markdown rangés dans le dossier `tasks/`, à la racine du dépôt. L'état d'un ticket est donné par le dossier qui le contient :

| Dossier | État |
|---|---|
| `tasks/backlog/` | Besoin identifié, pas encore commencé |
| `tasks/active/` | En cours de réalisation |
| `tasks/done/` | Terminé et validé |

Changer l'état d'un ticket revient donc à déplacer son fichier, de préférence avec `git mv` pour conserver l'historique. Ce choix rend l'avancement visible d'un coup d'œil dans n'importe quel explorateur de fichiers. Son inconvénient est qu'un déplacement peut casser les liens pointant vers le ticket : il faut les vérifier lors du déplacement.

L'[outil de visualisation](tools/viewer.md) présente ces états sous forme de tableau. Il est facultatif.

### Identifiant et nom de fichier

Chaque ticket reçoit un identifiant unique et définitif, de la forme `T-001`, `T-002`, etc. La numérotation est globale à tout le dépôt. Pour attribuer un nouvel identifiant, on prend le numéro le plus élevé existant, tous dossiers confondus, et on l'incrémente.

Le nom du fichier associe l'identifiant à un court résumé en anglais, en minuscules et séparé par des tirets : `T-001-open-snake-window.md`. L'identifiant ne change jamais, même si le ticket est renommé ou déplacé.

### Contenu

Un ticket commence par quelques métadonnées en YAML, suivies d'une description en français. Le modèle à copier se trouve dans [tasks/TEMPLATE.md](../tasks/TEMPLATE.md).

Les métadonnées se limitent à l'identifiant, au titre, au domaine concerné (par exemple `engine`, `snake`, `docs` ou `workflow`), à la date de création et aux tickets bloquants. Le corps du ticket décrit le contexte, l'objectif et surtout les **critères de validation**, qui permettent de savoir sans ambiguïté quand la tâche est terminée.

Ce format est volontairement minimal. D'autres champs (version cible, priorité) pourront être ajoutés lorsqu'un besoin réel se présentera.

### Dépendances entre tickets

Le champ `blocked_by` liste les tickets qui doivent être terminés avant celui-ci, par exemple `blocked_by: [T-011, T-012]`. Une liste vide, `[]`, signifie que rien ne le bloque.

Une seule règle s'applique : **on ne travaille sur un ticket que si tous ceux de son `blocked_by` sont dans `tasks/done/`.** Le blocage n'est donc pas un état à tenir à jour, il se déduit de l'emplacement des fichiers. Si un blocage apparaît en cours de route, on ajoute le ticket concerné à la liste et la tâche retourne dans le backlog. Deux tickets ne peuvent pas s'attendre l'un l'autre, directement ou par l'intermédiaire d'autres tickets : s'ils sont inséparables, on les fusionne.

Le même champ sert à découper un sujet encore vague. On ouvre le ticket, on en discute, puis on en tire des tickets plus précis, ajoutés à son `blocked_by`. Le ticket d'origine retourne dans le backlog pendant qu'ils avancent. Une fois qu'ils sont terminés, on le reprend pour vérifier que son objectif est atteint, puis on le clôture ou on en tire de nouveaux tickets.

Il n'existe volontairement pas de champ distinct pour les sous-tâches. Qu'un ticket soit un morceau d'un sujet ou un simple prérequis, la conséquence est la même : l'autre attend. Si la nuance est utile, une phrase dans le ticket suffit.

Le lien est écrit uniquement dans le ticket qui attend. En l'ouvrant, on voit ainsi tout ce qui le bloque, sans risque que deux fichiers se contredisent. En contrepartie, un ticket n'indique pas ceux qu'il bloque lui-même : il faut chercher son identifiant dans `tasks/` pour les trouver.

### Suivi d'un ticket

Un ticket peut recevoir des commentaires, qui racontent le déroulement du travail : ce qui a été fait, ce qui reste à faire, un blocage, une décision. Ils permettent de reprendre une tâche plus tard sans avoir à reconstituer son histoire.

Ils sont écrits dans le ticket lui-même, dans une section « Suivi » placée à la fin et créée au premier commentaire. Tout ce qui concerne la tâche se lit ainsi au même endroit et se déplace avec elle. Chaque commentaire a pour titre la date, l'heure locale et son auteur, par exemple `### 2026-12-27 14:30 — Claude`. Son contenu est libre et court.

Un nouveau commentaire s'ajoute à la suite des autres, sans les réécrire. Si l'un d'eux est faux ou dépassé, on le corrige dans un nouveau commentaire, ce qui garde une trace fiable de ce qui était su à chaque moment.

L'usage reste volontairement souple : aucun commentaire n'est obligatoire, et Claude en écrit lorsque l'humain le demande. Des règles plus précises pourront être posées si l'expérience en montre le besoin. Les commentaires ne remplacent pas la documentation, où sont reportées les connaissances durables.

## Rétrospectives

À la fin de chaque jeu, une courte rétrospective fait le point : ce qui a été appris, ce qui a bien fonctionné, les frictions rencontrées par l'humain ou par Claude, et ce qu'il faudrait simplifier ou améliorer. Les améliorations jugées utiles deviennent des tickets. Le format et l'emplacement des rétrospectives seront définis lors de la première d'entre elles.

## Faire évoluer le workflow

Ce workflow est un produit à part entière, au même titre que le moteur et les jeux. Toute étape peut être modifiée, simplifiée ou supprimée si elle n'apporte pas de bénéfice concret. Les évolutions sont proposées, validées par l'humain, puis versionnées comme n'importe quel autre changement.
