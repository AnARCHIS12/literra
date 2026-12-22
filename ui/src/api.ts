export type Genre = 'texte' | 'texte_long' | 'nombre' | 'date' | 'image'
export type Public = 'tous_les_visiteurs' | 'membres' | 'responsable'

export interface Champ { nom: string; genre: Genre }
export interface Entite {
  singulier: string
  pluriel: string
  champs: Champ[]
  consulter: Public
  chercher: boolean
  ajouter: Public
  modifier: Public
  supprimer: Public
  emprunter: Public | null
}
export interface Etat {
  appli: { nom: string; entites: Entite[]; ambiance: { teinte: string; sombre: boolean } }
  moi: { nom: string; role: 'membres' | 'responsable' } | null
  installation: boolean
}
export interface Chose {
  id: number
  valeurs: Record<string, string>
  emprunte: boolean
  emprunteur: string | null
  a_moi: boolean
}

export class Refus extends Error {
  constructor(public readonly code: string) {
    super(code)
  }
}

async function envoyer(methode: string, chemin: string, corps?: BodyInit, type = 'application/json'): Promise<unknown> {
  let reponse: Response
  try {
    reponse = await fetch(chemin, { method: methode, body: corps, headers: { 'x-littera': '1', 'content-type': type } })
  } catch {
    throw new Refus('reseau')
  }
  const texte = await reponse.text()
  if (reponse.ok) return texte ? JSON.parse(texte) : null
  // Une réponse d'erreur sans JSON (corps trop gros, par exemple) reste une saisie invalide.
  const erreur = texte.startsWith('{') ? (JSON.parse(texte) as { erreur?: string }).erreur : undefined
  throw new Refus(erreur ?? 'invalide')
}

const chose = (e: Entite, id?: number) => `/api/choses/${encodeURIComponent(e.pluriel)}${id === undefined ? '' : `/${id}`}`

export const api = {
  etat: () => envoyer('GET', '/api/appli') as Promise<Etat>,
  identifier: (route: 'inscription' | 'connexion', nom: string, mot_de_passe: string, code: string) =>
    envoyer('POST', `/api/${route}`, JSON.stringify({ nom, mot_de_passe, code: code || null })),
  sortir: () => envoyer('POST', '/api/deconnexion'),
  lister: (e: Entite, q: string) => envoyer('GET', `${chose(e)}?q=${encodeURIComponent(q)}`) as Promise<Chose[]>,
  enregistrer: (e: Entite, valeurs: Record<string, string>, id?: number) =>
    envoyer(id === undefined ? 'POST' : 'PUT', chose(e, id), JSON.stringify({ valeurs })),
  supprimer: (e: Entite, id: number) => envoyer('DELETE', chose(e, id)),
  emprunter: (e: Entite, id: number) => envoyer('POST', `${chose(e, id)}/emprunt`),
  rendre: (e: Entite, id: number) => envoyer('DELETE', `${chose(e, id)}/emprunt`),
  deposer: (fichier: File) =>
    envoyer('POST', '/api/images', fichier, 'application/octet-stream') as Promise<{ nom: string }>,
}
