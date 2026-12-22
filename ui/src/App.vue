<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { api, type Etat, type Public } from './api'
import Acces from './Acces.vue'
import Collection from './Collection.vue'
import { langue, langues, t, tErreur } from './i18n'

const etat = ref<Etat | null>(null)
const panne = ref('')
const acces = ref(false)
const choix = ref(0)

async function charger() {
  try {
    etat.value = await api.etat()
    acces.value = false
    panne.value = ''
  } catch (e) {
    panne.value = e instanceof Error ? e.message : 'interne'
  }
}

async function sortir() {
  await api.sortir()
  await charger()
}

const permis = (p: Public) =>
  p === 'tous_les_visiteurs' || (etat.value?.moi != null && (p === 'membres' || etat.value.moi.role === 'responsable'))
const entite = computed(() => etat.value?.appli.entites[choix.value])

watch(etat, (e) => {
  if (!e) return
  document.title = e.appli.nom
  document.documentElement.dataset.teinte = e.appli.ambiance.teinte
  document.documentElement.dataset.sombre = String(e.appli.ambiance.sombre)
})
onMounted(charger)
</script>

<template>
  <p v-if="panne" class="erreur" role="alert">{{ tErreur(panne) }}</p>
  <template v-if="etat">
    <header class="entete">
      <h1>{{ etat.appli.nom }}</h1>
      <div class="actions">
        <select v-model="langue" :aria-label="t('langue')">
          <option v-for="l in langues" :key="l" :value="l">{{ l.toUpperCase() }}</option>
        </select>
        <template v-if="etat.moi">
          <span class="moi">{{ etat.moi.nom }}<small v-if="etat.moi.role === 'responsable'"> · {{ t('responsable') }}</small></span>
          <button @click="sortir">{{ t('sortir') }}</button>
        </template>
        <button v-else class="fort" @click="acces = true">{{ t('connexion') }}</button>
      </div>
    </header>
    <main>
      <Acces v-if="etat.installation || acces" :installation="etat.installation" @fait="charger" @fermer="acces = false" />
      <nav v-if="etat.appli.entites.length > 1" class="actions">
        <button v-for="(e, i) in etat.appli.entites" :key="e.pluriel" :class="{ fort: i === choix }" @click="choix = i">{{ e.pluriel }}</button>
      </nav>
      <template v-if="entite && !etat.installation">
        <Collection
          v-if="permis(entite.consulter)"
          :key="entite.pluriel + (etat.moi?.nom ?? '')"
          :entite="entite"
          :ajout="permis(entite.ajouter)"
          :modification="permis(entite.modifier)"
          :suppression="permis(entite.supprimer)"
          :emprunt="entite.emprunter != null && permis(entite.emprunter)"
          :responsable="etat.moi?.role === 'responsable'"
        />
        <Acces v-else-if="!acces" :installation="false" @fait="charger" @fermer="acces = false" />
      </template>
    </main>
  </template>
</template>
