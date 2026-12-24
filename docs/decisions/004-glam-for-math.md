# glam pour les calculs 3D

Décision validée le 2026-12-24, dans le cadre du ticket T-001.

## Contexte

Placer un objet dans une scène, l'orienter et le projeter à l'écran repose sur des calculs de vecteurs, de matrices et de quaternions. Ni Rust ni wgpu ne fournissent ces outils, dont le moteur a besoin dès le Snake.

## Décision

Le moteur et les jeux utilisent **glam**, une bibliothèque mathématique écrite en Rust, simple, rapide et très répandue dans l'écosystème du jeu.

## Options écartées

**nalgebra** est plus complète, mais plus complexe à utiliser, et vise surtout le calcul scientifique. **Écrire ces calculs nous-mêmes** serait formateur, mais les erreurs de signe ou d'ordre de multiplication sont difficiles à repérer lorsqu'on débute en rendu 3D, pour un bénéfice faible.

## Conséquences

Contrairement à wgpu et winit, glam n'est pas isolée dans un module : ses types servent partout, y compris dans les jeux. Masquer des types aussi élémentaires ajouterait du code sans rien apporter. En contrepartie, la remplacer toucherait l'ensemble du code.

## Réévaluation

Le choix sera revu si un besoin concret n'est pas couvert, ou si des mesures désignent ces calculs comme un goulot d'étranglement.
