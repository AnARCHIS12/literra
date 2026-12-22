<script setup lang="ts">
import { ref } from 'vue'
import { api, Refus } from './api'
import { t, tErreur } from './i18n'

const props = defineProps<{ installation: boolean }>()
const emit = defineEmits<{ fait: []; fermer: [] }>()

const nouveau = ref(props.installation)
const nom = ref('')
const motDePasse = ref('')
const code = ref('')
const erreur = ref('')

async function envoyer() {
  erreur.value = ''
  try {
    await api.identifier(nouveau.value ? 'inscription' : 'connexion', nom.value, motDePasse.value, code.value)
    emit('fait')
  } catch (e) {
    erreur.value = e instanceof Refus ? e.code : 'interne'
  }
}
</script>

<template>
  <form class="carte formulaire acces" @submit.prevent="envoyer">
    <h2>{{ installation ? t('installer') : nouveau ? t('inscription') : t('connexion') }}</h2>
    <label>{{ t('nom') }}<input v-model="nom" required minlength="2" maxlength="40" autocomplete="username" /></label>
    <label>{{ t('motDePasse') }}<input v-model="motDePasse" type="password" required :minlength="nouveau ? 10 : 1" :autocomplete="nouveau ? 'new-password' : 'current-password'" /></label>
    <label v-if="installation">{{ t('code') }}<input v-model="code" required autocomplete="off" /></label>
    <p v-if="erreur" class="erreur" role="alert">{{ tErreur(erreur) }}</p>
    <button class="fort">{{ nouveau ? t('inscription') : t('connexion') }}</button>
    <div v-if="!installation" class="actions">
      <button type="button" @click="nouveau = !nouveau">{{ nouveau ? t('connexion') : t('inscription') }}</button>
      <button type="button" @click="emit('fermer')">{{ t('annuler') }}</button>
    </div>
  </form>
</template>
