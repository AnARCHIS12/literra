# Littéra

Littéra est un langage de programmation dont le code source est écrit comme un texte littéraire structuré.

Le fichier .lit est un véritable programme : le compilateur l'analyse et produit un exécutable natif.

## Premier programme

    application "Bonjour"

    Lorsque l'application commence,
    elle affiche "Bonjour, monde !".

Compilation :

    cargo run -- construire examples/bonjour.lit
    ./examples/bonjour

Ou avec un nom de sortie explicite :

    cargo run -- compiler examples/bonjour.lit --sortie bonjour

## Interaction

    application "Salutation"

    Lorsque l'application commence,
    elle demande "Comment vous appelez-vous ?" et mémorise la réponse dans "nom".
    elle affiche "Bonjour, {nom} !".

Puis :

    cargo run -- construire examples/salutation.lit
    ./examples/salutation

## Commandes

    littera vérifier programme.lit
    littera construire programme.lit
    littera compiler programme.lit --sortie mon_programme
    littera --version

La version 0.1 cible Linux et utilise Rust comme backend natif. L'auteur du programme Littéra n'écrit pas de Rust.

## Principes

- Le texte Littéra est le code source.
- La grammaire est déterministe.
- Les erreurs sont expliquées en français.
- Le compilateur ne dépend d'aucun framework externe.
- Le langage pourra évoluer vers les données, conditions, fonctions, fichiers, réseau, interfaces et plusieurs backends.
