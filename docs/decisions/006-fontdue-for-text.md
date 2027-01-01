# Affichage du texte : fontdue et la police Rubik

Décision validée le 2027-01-01, dans le cadre du ticket T-026.

## Contexte

L'[interface du Snake](../games/snake.md#interface) est faite de textes courts, avec accents, en une ou deux tailles. Certains changent en cours de partie, comme le score. wgpu ne fournit aucun affichage de texte : il faut lire une police, en tirer l'image de chaque lettre, puis dessiner ces images au bon endroit.

## Décision

Le moteur utilise **fontdue** pour lire la police et convertir chaque lettre en image. Le dessin reste **notre propre code** : les lettres sont rangées dans une texture commune, et chaque caractère affiché est un rectangle qui y pioche la sienne. Changer un texte ne demande donc aucune nouvelle conversion, sauf si une lettre ou une taille n'a pas encore servi.

La police est **Rubik**, dans une graisse fixe. Ses formes géométriques aux coins arrondis s'accordent avec les cubes unis du jeu et restent lisibles en petit. Sa licence, la SIL Open Font License, permet de la distribuer dans un dépôt public si son texte l'accompagne.

## Options écartées

**glyphon** est la bibliothèque la plus complète, avec les écritures complexes et les émojis. Elle dépasse largement le besoin, et sa dernière version publiée, la 0.12, demande wgpu 30 alors que le moteur utilise la version 31.

**wgpu_text** est compatible et demanderait peu de code. Elle est cependant peu utilisée, et chaque mise à jour de wgpu dépendrait de la sienne.

**Dessiner nous-mêmes les lettres** éviterait toute dépendance, mais imposerait de créer chaque caractère, accents compris, pour une seule apparence possible.

Côté polices, **Press Start 2P** et **Pixelify Sans** ont un style pixel qui s'accorde moins bien avec des cubes lisses. La première est aussi très large, donc moins adaptée au rappel des contrôles.

## Conséquences

fontdue ne connaît pas wgpu : les deux se mettent à jour séparément. Elle reste interne au moteur, et un jeu demande seulement à afficher un texte. En contrepartie, le shader, la texture des lettres et le placement du texte sont à écrire et à maintenir.

La mise en page reste simple : ni émojis, ni écritures complexes comme l'arabe. Pour rester net, un texte demande de convertir à nouveau ses lettres lorsque sa taille à l'écran change.

fontdue ne sait pas régler la graisse d'une police variable, et Rubik est surtout diffusée sous cette forme. Il faut donc un fichier à graisse fixe. Rubik ne contient pas non plus les flèches `← ↑ → ↓` : les contrôles s'écrivent en toutes lettres.

## Réévaluation

Le choix sera revu si un jeu a besoin d'une écriture complexe, d'émojis ou de longs textes mis en forme, ou si des mesures désignent le texte comme un goulot d'étranglement.
