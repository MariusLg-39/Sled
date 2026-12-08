# Sled

## Qu'est-ce que Sled ?

Sled est un outil qui permet d'installer n'importe quel paquet sur n'importe quelle distribution en utilisant des conteneurs. Vous pourrez donc installer un .deb sous Fedora ou sous Arch.

## Pourquoi Sled ?

Des projets bien plus avancés existent, comme AppImage ou Flatpak. Cependant, le but premier de Sled est d'améliorer mes compétences en programmation et dans le domaine des conteneurs. Le but secondaire est d'essayer de régler les problèmes liés aux technologies déjà existantes. Avec Sled, il n'y a pas besoin d'attendre qu'un Flatpak soit créé, car on peut directement utiliser le paquet disponible.

Distrobox résout déjà une partie du problème, mais il demande encore beaucoup d'étapes manuelles.

## Fonctionnement général

L'utilisateur donne un paquet à Sled. Celui-ci le reconnaît automatiquement, l'installe dans l'image de la bonne famille, puis l'exporte comme une appli native.

## Commandes

| Commande | Rôle | Exemple |
| --- | --- | --- |
| `install` | Installe un paquet local dans le bon conteneur | `sled install appli.deb` |

## Feuille de route

Le prototype (v0.1) fonctionne. Cette feuille de route a pour but de mener le projet à une v1 stable en huit phases, puis d'ouvrir la porte aux applis Windows avec Wine.

## Où en est Sled ?

Le prototype installe un paquet .deb ou .rpm dans le bon conteneur et le rend utilisable comme une appli native. Concrètement, il sait déjà :

- reconnaître un .deb ou un .rpm à sa signature, avec des tests automatiques ;
- choisir entre Debian, Ubuntu et Fedora, en lisant la version d'un .deb ;
- créer le conteneur s'il manque, avec l'accès à l'écran (Wayland et X11), au son, à la carte graphique et au dossier personnel ;
- installer le paquet et ses dépendances ;
- exporter les applis visibles dans le lanceur de KDE Plasma et de rofi, avec un script de lancement par appli.

Ce qui manque surtout : garder la trace de ce qui est installé, désinstaller, isoler les applis et respecter le thème du bureau.

## À venir

### v0.2 - Fondations

Connaître les applications installées, pouvoir les lister, les désinstaller, et ajouter une commande pour lancer une appli en ligne de commande. Tout cela sans laisser de fichiers résiduels inutiles.

### v0.3 - Paquets Arch (sans AUR)

Ajouter les paquets Arch aux paquets pris en charge. Cependant, les paquets venant de l'AUR ne seront pas pris en charge, pour des raisons de sécurité.

### v0.4 - Intégration au bureau et thème

Faire en sorte que les applications installées avec Sled utilisent le thème système actuel de l'utilisateur : même thème, mêmes couleurs, mêmes polices.

### v0.5 - Optimisation de l'espace disque

Réduire au maximum la place qu'occupent Sled et les applications installées avec lui sur le disque. Cela passera par des images plus légères et une commande de nettoyage.

### v0.6 à v0.7 - Isolation, niveau par niveau

Pour améliorer la sécurité, il faudra être capable d'isoler correctement les applications, sans pour autant casser le principe de Sled.

### v0.8 - Interface au double-clic

Permettre d'installer des paquets d'un double-clic sur leur icône. Cela ouvrira une petite interface d'installation, afin de rendre Sled plus intuitif pour les utilisateurs peu expérimentés.

### v0.9 - Prise en charge de GNOME

Pour le moment, Sled fonctionne sous KDE, mais il est prévu de le rendre compatible avec d'autres environnements de bureau par la suite.

### v1.0 - Futur de l'application

À l'avenir, j'aimerais que Sled permette également d'installer des applications Windows à l'aide de Wine, et des applications macOS grâce à Darling, quand celui-ci sera plus mature.
