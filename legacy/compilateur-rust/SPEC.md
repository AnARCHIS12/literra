# Spécification Littéra

## Version

Spécification 0.1 — frontend compilable.

Le dépôt contient désormais une chaîne de compilation fonctionnelle pour le sous-ensemble défini par `spec/grammar.ebnf`. Les fonctionnalités web, graphiques, mobiles et les bibliothèques système complètes restent des étapes de construction du langage, et ne sont pas présentées comme déjà implémentées.

## Grammaire

La grammaire normative est publiée dans `spec/grammar.ebnf`.

La prose littéraire n'est pas analysée par un modèle d'IA et ne dépend d'aucun service distant. Les constructions valides sont reconnues par un analyseur syntaxique déterministe.

## Pipeline normatif

    .lit
      -> lexeur
      -> analyse syntaxique
      -> AST Littéra
      -> analyse sémantique
      -> système de types
      -> Littéra IR
      -> backend
      -> cible

Le backend natif actuel génère du Rust comme étape de génération de code, mais Rust n'est pas la définition sémantique de Littéra. L'IR est une couche indépendante destinée à accueillir plusieurs backends.

## Compatibilité

Une version majeure peut modifier la grammaire ou la sémantique.

Une version mineure ajoute des constructions compatibles lorsque cela est possible.

Les programmes pourront déclarer explicitement leur version avec une construction normative future :

    langage Littéra 1

## Principes de conception

1. Déterminisme.
2. Compilation reproductible.
3. Portabilité.
4. Sécurité par défaut.
5. Interopérabilité.
6. Lisibilité humaine.
7. Aucun service distant obligatoire.
8. Aucun runtime propriétaire obligatoire.
9. Performances mesurables.
10. Utilisabilité par des développeurs expérimentés.

## Ce que Littéra n'est pas

Littéra n'est pas :
- un chatbot qui transforme une demande en code ;
- un générateur de pseudocode ;
- une interface no-code ;
- une surcouche de Rust ;
- un simple moteur de templates.

Le texte source possède une syntaxe et une sémantique propres.

## État d'implémentation

Le frontend actuel couvre notamment :
- programmes et point d'entrée ;
- fonctions et paramètres typés ;
- structures et champs ;
- constantes ;
- affichage et saisie ;
- variables et affectations ;
- retours ;
- conditions ;
- boucles ;
- appels de fonctions ;
- accès aux champs ;
- expressions arithmétiques, comparaisons et booléens ;
- types primitifs et types composés de base ;
- IR indépendante du backend ;
- génération native initiale.

Les prochaines étapes doivent transformer cette base en plateforme générale : bibliothèque standard, modules et paquets, serveur HTTP, JSON, accès aux données, asynchronisme, GUI, WebAssembly, Android, LSP, formatage, gestionnaire de paquets, ABI et tests de conformité.

## Évolution

Le compilateur doit évoluer par incréments vérifiables. Une fonctionnalité n'est considérée comme implémentée que lorsqu'elle possède :
- une syntaxe spécifiée ;
- une représentation AST ;
- une sémantique définie ;
- une validation de types si nécessaire ;
- une représentation IR ;
- au moins un backend fonctionnel ;
- des tests automatisés ;
- une documentation correspondante.
