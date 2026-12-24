# Principes

Ce document rassemble les règles durables qui guident les décisions du projet, qu'elles concernent le moteur, les jeux, les outils ou la manière de travailler. Quand un choix n'est pas évident, c'est ici qu'on revient pour trancher.

Ces principes sont volontairement stables. Ils peuvent évoluer, mais leur modification relève toujours d'une décision humaine : Claude peut proposer une évolution et signaler une contradiction, jamais changer un principe de lui-même.

## Les jeux pilotent le moteur

Le moteur n'est pas développé pour lui-même, mais pour répondre aux besoins concrets des jeux qui l'utilisent. Une fonctionnalité n'entre dans le moteur que lorsqu'un jeu en a réellement besoin, et non parce qu'elle pourrait servir un jour.

Ce principe protège contre le piège classique des moteurs maison : passer des années à construire une architecture générique pour des jeux qui n'existent pas. En partant d'un besoin réel, on sait ce qu'il faut construire, comment le tester et quand s'arrêter.

Concrètement, chaque jeu joue le rôle de test d'intégration grandeur nature. Il éprouve le moteur, mais aussi les outils, la documentation et la méthode de travail. Les premiers jeux sont inspirés de concepts connus et volontairement simplifiés, pour concentrer l'effort sur l'implémentation plutôt que sur le game design. Des prototypes techniques isolés restent possibles lorsqu'il faut mesurer ou valider une technologie précise.

## Du jouable, régulièrement

Chaque itération doit aboutir à un résultat concret : un jeu jouable, une fonctionnalité visible ou une mesure exploitable. Le projet avance par petites livraisons plutôt que par longues phases de préparation.

Sur un projet personnel mené en parallèle d'un travail, la motivation est une ressource à part entière. Voir quelque chose fonctionner entretient l'élan, alors qu'un chantier invisible pendant des mois finit souvent abandonné. Les résultats réguliers permettent aussi de corriger le cap tôt, avant qu'une mauvaise direction ne coûte cher.

Cela implique de résister à la tentation de tout préparer avant de commencer. L'outillage, la documentation et l'architecture se construisent au fil des jeux, pas en amont.

## La performance dès la conception

La performance est une exigence de conception, pas une optimisation qu'on ajoute en fin de parcours. L'objectif est de tirer le meilleur résultat visuel et ludique de chaque unité de calcul, dans l'esprit des premiers jeux d'id Software : des solutions algorithmiques astucieuses plutôt que de la puissance brute pour compenser une architecture maladroite.

Ce principe ne signifie pas qu'il faut tout optimiser d'avance. Les décisions d'optimisation doivent s'appuyer sur des **mesures**, pas sur l'intuition : on mesure, on identifie le vrai goulot d'étranglement, on corrige, puis on mesure à nouveau pour vérifier le gain. Des budgets (temps de frame, mémoire, chargement) et une configuration matérielle de référence modeste seront définis progressivement pour donner un cadre à ces mesures.

À noter : un rendu stylisé ne garantit pas un rendu peu coûteux. L'éclairage dynamique sophistiqué visé par le projet peut être exigeant, et c'est justement là que la sobriété prend son sens : concentrer les ressources sur les effets qui comptent vraiment à l'œil.

## Maîtriser sans tout réinventer

Le projet vise la maîtrise technique : comprendre et contrôler l'architecture du moteur et ses composants critiques. Cela n'impose pas de tout réécrire soi-même.

Des bibliothèques existantes peuvent être utilisées pour le fenêtrage, les entrées, l'audio, la physique ou d'autres briques de bas niveau, dès lors qu'elles servent le projet et que leur licence est compatible. Le choix d'une bibliothèque est une décision d'architecture à part entière : on évalue ce qu'elle apporte, ce qu'elle impose et la facilité à la remplacer si besoin.

De la même façon, le projet ne cherche pas à recréer ce qui existe déjà très bien ailleurs. La modélisation 3D se fait dans Blender, et le moteur se concentre sur ce qui fait sa spécificité.

## AI-first, Human-capable

Claude Code est l'assistant principal du projet : il participe à la réflexion, au code, à la documentation et à l'organisation. Mais l'écosystème ne doit jamais dépendre de lui pour fonctionner.

L'humain reste décisionnaire sur l'architecture, les règles et les arbitrages importants. Toute opération que Claude réalise doit pouvoir être faite par un humain de manière relativement simple : à la main, avec un outil graphique pour les opérations courantes, ou avec une commande pour les opérations techniques. Humain et IA s'appuient autant que possible sur les mêmes données, les mêmes outils et les mêmes règles.

Pour rester indépendant d'un fournisseur d'IA, le projet privilégie des formats ouverts et textuels (Markdown, fichiers de configuration lisibles), des actions traçables et versionnées dans Git, et des résultats vérifiables par des tests. Si Claude devait être remplacé demain, le projet devrait pouvoir continuer sans perte de connaissance.

Ce principe ne justifie pas pour autant d'empiler des couches techniques uniquement pour faciliter le travail de l'IA.

## La documentation au centre

La documentation est la source de vérité du projet : objectifs, règles, procédures et connaissances y sont consignés. Elle n'est pas un ensemble de documents fondateurs qu'on écrit une fois puis qu'on oublie, mais une base vivante, mise à jour au fil du travail.

Chaque règle n'est écrite qu'**à un seul endroit**. Les autres supports (instructions de Claude, outils, scripts) y renvoient ou l'appliquent, mais ne la recopient pas. Sans cela, les copies divergent tôt ou tard et plus personne ne sait laquelle fait foi.

La documentation décrit l'intention ; le code et les tests prouvent le comportement réel. Quand les deux divergent, l'écart est signalé puis corrigé, soit dans le code, soit dans la documentation.

## Le minimum utile

Aucune automatisation, procédure ou outil n'est introduit sans besoin constaté. On commence par la solution la plus simple qui fonctionne, et on ne l'enrichit que lorsqu'une friction réelle apparaît.

Chaque mécanisme a un coût : il faut le concevoir, le documenter, le maintenir et l'apprendre. Un outil construit pour un besoin hypothétique risque de figer de mauvaises hypothèses et de détourner l'effort des jeux. À l'inverse, un besoin observé indique précisément quoi construire.

Ce principe vaut aussi dans l'autre sens : tout mécanisme existant peut être simplifié ou supprimé s'il ne rend plus service. Une procédure n'est pas légitime simplement parce qu'elle existe. Enfin, l'effort reste proportionné : une modification triviale ne mérite pas une procédure lourde.

## La liberté d'expérimenter

Gleipnir est aussi un terrain d'expérimentation, techniquement comme méthodologiquement. Explorer des pistes atypiques, se tromper, revenir en arrière ou refondre un système sont des démarches légitimes.

Les impasses et les résultats négatifs font partie de l'apprentissage, à condition d'en tirer des leçons. C'est le rôle des rétrospectives menées après chaque jeu : comprendre ce qui a fonctionné, ce qui a coincé, et ajuster le moteur, les outils et la méthode en conséquence.

Cette liberté s'exerce dans le cadre des autres principes : elle autorise à changer d'approche, pas à renoncer à la maîtrise humaine ni à la documentation.
