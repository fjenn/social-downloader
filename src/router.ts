import { createRouter, createWebHistory } from 'vue-router';
import HomeView from './views/app/HomeView.vue';
import SettingsView from './views/app/SettingsView.vue';
import AboutView from './views/app/AboutView.vue';
import FullLayout from './layouts/FullLayout.vue';
import AppLayout from './layouts/AppLayout.vue';
import InstallView from './views/full/InstallView.vue';

const routes = [
  {
    path: '/install',
    component: FullLayout,
    children: [
      { path: '', name: 'install', component: InstallView },
    ],
  },
  {
    path: '/',
    component: AppLayout,
    children: [
      { path: '', name: 'home', component: HomeView },
      { path: 'settings', name: 'settings', component: SettingsView },
      { path: 'about', name: 'about', component: AboutView },
    ],
  },
  { path: '/:pathMatch(.*)*', redirect: { name: 'home' } },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
