import { ref, watchEffect } from 'vue'

const fr = {
  chercher: 'Chercher', ajouter: 'Ajouter', modifier: 'Modifier', supprimer: 'Supprimer', enregistrer: 'Enregistrer',
  annuler: 'Annuler', confirmer: 'Confirmer la suppression', connexion: 'Connexion', inscription: 'Créer un compte',
  sortir: 'Sortir', nom: 'Nom', motDePasse: 'Mot de passe (10 caractères au moins)', code: 'Code affiché dans le terminal',
  installer: 'Créez le compte responsable', responsable: 'Responsable', emprunter: 'Emprunter', rendre: 'Rendre',
  disponible: 'Disponible', indisponible: 'Emprunté', par: 'par', vide: 'Rien pour le moment.', langue: 'Langue',
  invalide: 'Saisie refusée. Vérifiez les champs.', interdit: 'Ce n’est pas permis.', identifiants: 'Nom ou mot de passe incorrect.',
  nom_pris: 'Ce nom est déjà pris.', attendre: 'Trop d’essais. Réessayez dans quelques minutes.',
  deja_emprunte: 'Quelqu’un vient de l’emprunter.', introuvable: 'Introuvable.', interne: 'Une erreur est survenue.',
  reseau: 'Le serveur ne répond pas.', plein: 'La place disponible est épuisée.', code_faux: 'Le code est incorrect.',
}
export type Cle = keyof typeof fr

// Le type impose les mêmes clés dans les quatre langues.
const dictionnaires: Record<'eo' | 'fr' | 'en' | 'es', Record<Cle, string>> = {
  eo: {
    chercher: 'Serĉi', ajouter: 'Aldoni', modifier: 'Ŝanĝi', supprimer: 'Forigi', enregistrer: 'Konservi',
    annuler: 'Nuligi', confirmer: 'Konfirmi la forigon', connexion: 'Ensaluti', inscription: 'Krei konton',
    sortir: 'Elsaluti', nom: 'Nomo', motDePasse: 'Pasvorto (almenaŭ 10 signoj)', code: 'Kodo montrita en la terminalo',
    installer: 'Kreu la konton de respondeco', responsable: 'Respondeculo', emprunter: 'Prunti', rendre: 'Redoni',
    disponible: 'Disponebla', indisponible: 'Pruntita', par: 'de', vide: 'Ankoraŭ nenio.', langue: 'Lingvo',
    invalide: 'La enigo estas rifuzita. Kontrolu la kampojn.', interdit: 'Tio ne estas permesita.', identifiants: 'Malĝusta nomo aŭ pasvorto.',
    nom_pris: 'Tiu nomo jam estas uzata.', attendre: 'Tro da provoj. Reprovu post kelkaj minutoj.',
    deja_emprunte: 'Iu ĵus pruntis ĝin.', introuvable: 'Ne trovita.', interne: 'Okazis eraro.',
    reseau: 'La servilo ne respondas.', plein: 'La disponebla spaco estas plena.', code_faux: 'La kodo estas malĝusta.',
  },
  fr,
  en: {
    chercher: 'Search', ajouter: 'Add', modifier: 'Edit', supprimer: 'Delete', enregistrer: 'Save',
    annuler: 'Cancel', confirmer: 'Confirm deletion', connexion: 'Sign in', inscription: 'Create an account',
    sortir: 'Sign out', nom: 'Name', motDePasse: 'Password (at least 10 characters)', code: 'Code shown in the terminal',
    installer: 'Create the manager account', responsable: 'Manager', emprunter: 'Borrow', rendre: 'Return',
    disponible: 'Available', indisponible: 'Borrowed', par: 'by', vide: 'Nothing yet.', langue: 'Language',
    invalide: 'Input rejected. Check the fields.', interdit: 'That is not allowed.', identifiants: 'Wrong name or password.',
    nom_pris: 'That name is taken.', attendre: 'Too many attempts. Try again in a few minutes.',
    deja_emprunte: 'Someone just borrowed it.', introuvable: 'Not found.', interne: 'Something went wrong.',
    reseau: 'The server is not responding.', plein: 'The available space is full.', code_faux: 'The code is wrong.',
  },
  es: {
    chercher: 'Buscar', ajouter: 'Añadir', modifier: 'Modificar', supprimer: 'Eliminar', enregistrer: 'Guardar',
    annuler: 'Cancelar', confirmer: 'Confirmar la eliminación', connexion: 'Entrar', inscription: 'Crear una cuenta',
    sortir: 'Salir', nom: 'Nombre', motDePasse: 'Contraseña (al menos 10 caracteres)', code: 'Código mostrado en el terminal',
    installer: 'Crea la cuenta responsable', responsable: 'Responsable', emprunter: 'Tomar prestado', rendre: 'Devolver',
    disponible: 'Disponible', indisponible: 'Prestado', par: 'por', vide: 'Nada todavía.', langue: 'Idioma',
    invalide: 'Datos rechazados. Revisa los campos.', interdit: 'No está permitido.', identifiants: 'Nombre o contraseña incorrectos.',
    nom_pris: 'Ese nombre ya está en uso.', attendre: 'Demasiados intentos. Vuelve a probar en unos minutos.',
    deja_emprunte: 'Alguien acaba de tomarlo.', introuvable: 'No encontrado.', interne: 'Se ha producido un error.',
    reseau: 'El servidor no responde.', plein: 'No queda espacio disponible.', code_faux: 'El código es incorrecto.',
  },
}

export const langues = Object.keys(dictionnaires) as (keyof typeof dictionnaires)[]
const memoire = localStorage.getItem('langue')
// La langue du texte est le français : c'est celle de l'application par défaut.
export const langue = ref(langues.find((l) => l === memoire) ?? 'fr')
watchEffect(() => {
  localStorage.setItem('langue', langue.value)
  document.documentElement.lang = langue.value
})

export const t = (cle: Cle): string => dictionnaires[langue.value][cle]
export const tErreur = (code: string): string => t(code === 'code' ? 'code_faux' : code in fr ? (code as Cle) : 'interne')
