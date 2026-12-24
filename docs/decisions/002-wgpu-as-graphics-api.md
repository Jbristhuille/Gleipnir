# wgpu comme API graphique

Décision validée le 2026-12-24, dans le cadre du ticket T-001.

## Contexte

L'API graphique est l'interface par laquelle le moteur transmet au GPU des données, des shaders et des ordres de dessin. Le Snake n'a besoin que d'un rendu élémentaire, mais le choix doit aussi permettre, à terme, l'éclairage dynamique décrit dans la [vision](../vision.md).

## Décision

Le moteur utilise **wgpu**, une bibliothèque Rust qui s'appuie sur Vulkan, DirectX 12 ou Metal selon le système.

wgpu donne accès aux concepts du rendu moderne, compute shaders compris, en prenant en charge la mémoire du GPU et la synchronisation, qui sont les parties les plus délicates. Il ne fournit ni scène, ni éclairage, ni ombres : le moteur de rendu reste entièrement à concevoir, et c'est là que se situent l'identité visuelle du projet et, selon toute vraisemblance, l'essentiel des gains de performance.

## Options écartées

**Vulkan**, utilisé directement avec `ash`, est l'alternative la plus sérieuse. Il offre davantage de contrôle, un surcoût CPU minimal, le calcul asynchrone et un support complet du ray tracing matériel. En contrepartie, il demande beaucoup de code avant d'afficher un premier résultat, et ce code est `unsafe`, donc privé d'une partie des garanties de Rust. Aucun besoin connu des premiers jeux ne justifie ce coût, et sa marge de performance suppose une expertise à acquérir.

**OpenGL** est plus simple à aborder, mais son modèle est ancien, éloigné du fonctionnement des GPU actuels, et ses erreurs sont souvent silencieuses.

## Conséquences

On accepte un plafond de performance un peu plus bas qu'avec Vulkan, un support encore expérimental de certaines fonctions récentes et des mises à jour qui casseront parfois le code.

Pour garder la possibilité d'en changer, **seul le module de rendu connaît wgpu**. Un jeu demande à dessiner un cube à un endroit donné, il ne manipule jamais de ressource GPU. Il s'agit seulement d'isoler le code concerné, pas de construire une couche générique compatible avec plusieurs API. Une migration imposerait alors de réécrire le code qui parle au GPU et de gérer sa mémoire et sa synchronisation, mais épargnerait les jeux et le reste du moteur.

## Réévaluation

Si une scène réelle dépasse son budget de temps par image et que les mesures désignent wgpu comme responsable, un prototype Vulkan isolé permettra de comparer les deux solutions sur du concret. La question est aussi reposée à chaque rétrospective, car une migration coûte plus cher à mesure que le moteur de rendu grossit.
