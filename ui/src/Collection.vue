<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, Refus, type Chose, type Entite } from './api'
import { t, tErreur } from './i18n'

const props = defineProps<{
  entite: Entite
  ajout: boolean
  modification: boolean
  suppression: boolean
  emprunt: boolean
  responsable: boolean
}>()

const choses = ref<Chose[] | null>(null)
const recherche = ref('')
const erreur = ref('')
const saisie = ref<Record<string, string> | null>(null)
const modifie = ref<number | undefined>()
const aSupprimer = ref<number | null>(null)
let demande = 0

const images = props.entite.champs.filter((c) => c.genre === 'image')
const textes = props.entite.champs.filter((c) => c.genre !== 'image')

async function essayer(action: () => Promise<unknown>) {
  erreur.value = ''
  try {
    await action()
  } catch (e) {
    erreur.value = e instanceof Refus ? e.code : 'interne'
  }
}

async function charger() {
  const numero = ++demande
  await essayer(async () => {
    const recues = await api.lister(props.entite, recherche.value)
    // Une réponse lente ne doit pas écraser une recherche plus récente.
    if (numero === demande) choses.value = recues
  })
}

async function puisRecharger(action: () => Promise<unknown>) {
  await essayer(action)
  const echec = erreur.value
  await charger()
  erreur.value = echec || erreur.value
}

function ouvrir(chose?: Chose) {
  modifie.value = chose?.id
  saisie.value = { ...chose?.valeurs }
}

async function deposer(nom: string, evenement: Event) {
  const fichier = (evenement.target as HTMLInputElement).files?.[0]
  if (!fichier) return
  await essayer(async () => {
    const image = await api.deposer(fichier)
    if (saisie.value) saisie.value[nom] = image.nom
  })
}

async function enregistrer() {
  const valeurs = Object.fromEntries(Object.entries(saisie.value ?? {}).map(([k, v]) => [k, String(v)]))
  await essayer(async () => {
    await api.enregistrer(props.entite, valeurs, modifie.value)
    saisie.value = null
    await charger()
  })
}

function supprimer(id: number) {
  aSupprimer.value = null
  return puisRecharger(() => api.supprimer(props.entite, id))
}

onMounted(charger)
</script>

<template>
  <div class="barre">
    <input v-if="entite.chercher" v-model="recherche" type="search" :placeholder="t('chercher')" :aria-label="t('chercher')" @input="charger" />
    <button v-if="ajout" class="fort" @click="ouvrir()">{{ t('ajouter') }} : {{ entite.singulier }}</button>
  </div>
  <p v-if="erreur" class="erreur" role="alert">{{ tErreur(erreur) }}</p>

  <form v-if="saisie" class="carte formulaire" @submit.prevent="enregistrer">
    <label v-for="(c, i) in entite.champs" :key="c.nom">
      <span class="etiquette">{{ c.nom }}</span>
      <textarea v-if="c.genre === 'texte_long'" v-model="saisie[c.nom]" rows="4" maxlength="10000" :required="i === 0" />
      <template v-else-if="c.genre === 'image'">
        <input type="file" accept="image/png,image/jpeg,image/gif,image/webp" @change="deposer(c.nom, $event)" />
        <img v-if="saisie[c.nom]" :src="`/images/${saisie[c.nom]}`" alt="" class="apercu" />
      </template>
      <input v-else v-model="saisie[c.nom]" :type="c.genre === 'nombre' ? 'number' : c.genre === 'date' ? 'date' : 'text'" :maxlength="200" :required="i === 0" />
    </label>
    <div class="actions">
      <button class="fort">{{ t('enregistrer') }}</button>
      <button type="button" @click="saisie = null">{{ t('annuler') }}</button>
    </div>
  </form>

  <p v-if="choses && !choses.length" class="vide">{{ t('vide') }}</p>
  <ul class="grille">
    <li v-for="chose in choses" :key="chose.id" class="carte">
      <template v-for="c in images" :key="c.nom">
        <img v-if="chose.valeurs[c.nom]" :src="`/images/${chose.valeurs[c.nom]}`" :alt="chose.valeurs[entite.champs[0]!.nom] ?? ''" class="couverture" loading="lazy" />
      </template>
      <h2>{{ chose.valeurs[textes[0]?.nom ?? ''] }}</h2>
      <dl>
        <template v-for="c in textes.slice(1)" :key="c.nom">
          <template v-if="chose.valeurs[c.nom]">
            <dt>{{ c.nom }}</dt>
            <dd>{{ chose.valeurs[c.nom] }}</dd>
          </template>
        </template>
      </dl>
      <p v-if="entite.emprunter" class="statut" :class="{ pris: chose.emprunte }">
        {{ chose.emprunte ? t('indisponible') : t('disponible') }}
        <span v-if="chose.emprunteur">{{ t('par') }} {{ chose.emprunteur }}</span>
      </p>
      <div class="actions">
        <button v-if="emprunt && !chose.emprunte" class="fort" @click="puisRecharger(() => api.emprunter(entite, chose.id))">{{ t('emprunter') }}</button>
        <button v-if="emprunt && chose.emprunte && (chose.a_moi || responsable)" @click="puisRecharger(() => api.rendre(entite, chose.id))">{{ t('rendre') }}</button>
        <button v-if="modification" @click="ouvrir(chose)">{{ t('modifier') }}</button>
        <template v-if="suppression">
          <button v-if="aSupprimer !== chose.id" @click="aSupprimer = chose.id">{{ t('supprimer') }}</button>
          <template v-else>
            <button class="fort" @click="supprimer(chose.id)">{{ t('confirmer') }}</button>
            <button @click="aSupprimer = null">{{ t('annuler') }}</button>
          </template>
        </template>
      </div>
    </li>
  </ul>
</template>
