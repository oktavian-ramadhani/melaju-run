import { createApp, h, type DefineComponent } from 'vue';
import { createInertiaApp } from '@inertiajs/vue3';
import 'leaflet/dist/leaflet.css';
import '@fontsource/barlow-condensed/700.css';
import '@fontsource/barlow-condensed/800.css';
import '@fontsource/manrope/700.css';
import '@fontsource/manrope/800.css';
import '@fontsource/inter/400.css';
import '@fontsource/inter/500.css';
import '@fontsource/inter/600.css';
import '@fontsource/inter/700.css';
import '../css/tokens.css';
import '../css/shell.css';
import { installModalPopstateGuard } from './utils/modalHistory';
import ParticipantLayout from './layouts/ParticipantLayout.vue';

installModalPopstateGuard();

const pages = import.meta.glob<DefineComponent>('./pages/**/*.vue');

createInertiaApp({
  resolve: async (name) => {
    const loader = pages[`./pages/${name}.vue`];
    if (!loader) {
      throw new Error(`Inertia page not found: ${name}`);
    }
    const pageModule = await loader();
    const pageComponent = pageModule.default ?? (pageModule as unknown as DefineComponent);
    pageComponent.layout = pageComponent.layout ?? ParticipantLayout;
    return pageComponent;
  },
  setup({ el, App, props, plugin }) {
    createApp({ render: () => h(App, props) })
      .use(plugin)
      .mount(el);
  },
});
