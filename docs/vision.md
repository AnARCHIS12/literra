# Littéra — conception du langage

## 1. Nature

Littéra est un langage de programmation généraliste. Son innovation principale est que le programme est exprimé sous la forme d'un texte littéraire structuré.

Ce n'est ni du pseudocode, ni un générateur de code, ni un simple langage de script.

Un programme Littéra possède :
- une grammaire formelle ;
- une sémantique définie ;
- un système de types ;
- un compilateur ;
- une représentation intermédiaire propre ;
- des modules et paquets ;
- des bibliothèques ;
- plusieurs cibles d'exécution.

La liberté littéraire concerne la forme de l'expression, pas la sémantique : une phrase valide possède une interprétation déterministe.

## 2. Exemple

Un programme peut être écrit ainsi :

    application "Bibliothèque"

    La bibliothèque possède une collection de livres.

    Chaque livre possède un titre de type texte,
    un auteur de type texte
    et une année de type entier.

    Lorsque la personne demande les livres,
    la bibliothèque renvoie tous les livres
    classés du plus récent au plus ancien.

La même construction peut être écrite dans une forme plus explicite :

    application "Bibliothèque" {

        données {
            livre {
                titre : texte
                auteur : texte
                année : entier
            }
        }

        route GET "/livres" {
            retourner livres triés par année décroissante
        }
    }

Ces deux formes appartiennent au même langage.

## 3. Modèle d'exécution

Le compilateur suit :

    .lit
      -> lexeur
      -> analyse syntaxique
      -> AST
      -> analyse sémantique
      -> typage
      -> Littéra IR
      -> backend
      -> cible

L'IR Littéra doit rester indépendante de Rust, LLVM ou d'un autre backend.

## 4. Système de types

Types primitifs prévus :

    texte
    entier
    réel
    booléen
    octets
    caractère
    date
    durée
    identifiant

Types composés :

    liste<T>
    ensemble<T>
    dictionnaire<K, V>
    option<T>
    résultat<T, E>
    flux<T>

Structures :

    personne {
        nom : texte
        âge : entier
    }

Les types sont vérifiés à la compilation. L'inférence est autorisée lorsque le compilateur peut démontrer le type sans ambiguïté.

## 5. Contrôle

Conditions :

    Si la personne est authentifiée,
    elle peut publier l'article.
    Sinon,
    le serveur refuse la demande.

Boucles :

    Pour chaque livre dans les livres,
    afficher son titre.

Fonctions :

    Pour calculer le total,
    prendre les articles et additionner leur prix.
    retourner le résultat.

Les constructions peuvent également employer la forme structurée lorsque la précision est nécessaire.

## 6. Applications web

Littéra doit permettre de décrire une application web complète :

    application web "Bibliothèque"

    Le serveur écoute les demandes sécurisées.

    Lorsque quelqu'un demande "/livres",
    rechercher les livres dans la base de données
    puis renvoyer leur représentation JSON.

    Lorsque quelqu'un envoie un livre,
    vérifier son identité,
    valider les données,
    enregistrer le livre
    puis répondre avec le nouveau livre.

Le même projet peut contenir :
- serveur HTTP ;
- API ;
- pages ;
- composants ;
- état ;
- authentification ;
- base de données ;
- tâches asynchrones ;
- WebSocket ;
- fichiers statiques ;
- tests.

## 7. Applications graphiques

Littéra doit pouvoir déclarer des interfaces sans imposer un toolkit particulier au programmeur :

    écran "Accueil"

    Le titre est "Ma bibliothèque".

    Un bouton nommé "Ouvrir" apparaît.

    Lorsque la personne clique sur "Ouvrir",
    ouvrir l'écran "Bibliothèque".

Le backend choisit le toolkit de la cible.

## 8. Asynchronisme

Le langage doit disposer d'une abstraction native :

    lancer la recherche.

    Pendant que la recherche se déroule,
    l'application peut continuer son travail.

    Lorsque la recherche est terminée,
    afficher son résultat.

Cette abstraction doit se compiler vers les primitives de concurrence adaptées à chaque backend.

## 9. Sécurité

La bibliothèque standard devra fournir des primitives sûres pour :
- TLS ;
- hachage ;
- signatures ;
- chiffrement ;
- stockage sécurisé ;
- permissions ;
- validation des entrées ;
- authentification ;
- autorisation.

Le langage ne doit pas transformer la sécurité en simple convention documentaire.

## 10. Interopérabilité

Littéra devra pouvoir appeler des bibliothèques natives existantes via une ABI définie.

Interopérations prévues :
- C ;
- bibliothèques système ;
- WebAssembly ;
- APIs natives des plateformes.

Cette couche doit rester optionnelle pour les débutants.

## 11. Compilation multiplateforme

Cibles prévues à terme :

- Linux ;
- Windows ;
- macOS ;
- Android ;
- WebAssembly / navigateur ;
- serveur.

La portabilité est une propriété du compilateur et des bibliothèques, pas une promesse magique du langage.

## 12. Philosophie du compilateur

Une personne débutante doit pouvoir commencer par :

    Lorsque l'application commence,
    elle affiche "Bonjour".

Une personne expérimentée doit pouvoir descendre jusqu'à des constructions précises sans quitter Littéra.

Il ne doit donc pas exister un « mode débutant » séparé du langage : il existe plusieurs niveaux d'explicitation dans le même langage.

## 13. Objectif de qualité

Le projet doit être présentable à des développeurs expérimentés.

Cela implique :
- spécification publique ;
- grammaire formelle ;
- AST documenté ;
- IR documentée ;
- diagnostics déterministes ;
- tests de conformité ;
- tests de compilation ;
- tests de génération ;
- tests de sécurité ;
- benchmarks ;
- CI ;
- versionnage sémantique ;
- documentation du compilateur ;
- exemples réels.

Un programme Littéra doit être maintenable plusieurs années après son écriture.
