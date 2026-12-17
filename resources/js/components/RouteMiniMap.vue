<script setup lang="ts">
import { ref } from 'vue';
import AppIcon from './AppIcon.vue';

defineProps<{
    eventName: string;
    meetingPoint: string;
    routeSummary: string;
    routeRevisionLabel: string;
    routePublished: boolean;
}>();

const showTextVersion = ref(false);
</script>

<template>
    <section class="route-card" aria-labelledby="route-section-heading">
        <div class="route-card-head">
            <div class="route-heading-wrap">
                <AppIcon name="route" :size="18" />
                <h2 id="route-section-heading" class="route-heading">Peta rute & titik kumpul</h2>
            </div>
            <span class="meta-text">{{ routeRevisionLabel }}</span>
        </div>

        <template v-if="routePublished">
            <div class="route-map-frame">
                <svg
                    viewBox="0 0 340 190"
                    class="route-svg"
                    role="img"
                    :aria-label="`Miniatur peta rute ${eventName} dengan titik start, finis, dan water station`"
                >
                    <rect width="340" height="190" fill="#F2F5F9" />

                    <!-- Simplified urban road blocks -->
                    <rect x="20" y="20" width="84" height="48" rx="6" fill="#E3EAF3" />
                    <rect x="118" y="20" width="96" height="48" rx="6" fill="#E3EAF3" />
                    <rect x="228" y="20" width="92" height="48" rx="6" fill="#E3EAF3" />
                    <rect x="20" y="82" width="84" height="58" rx="6" fill="#E3EAF3" />
                    <rect x="118" y="82" width="96" height="58" rx="6" fill="#DCE5F2" />
                    <rect x="228" y="82" width="92" height="58" rx="6" fill="#E3EAF3" />
                    <rect x="20" y="152" width="300" height="22" rx="6" fill="#E3EAF3" />

                    <!-- Road corridors -->
                    <path d="M12 75 H328 M12 146 H328 M111 12 V180 M221 12 V180" stroke="#FFFFFF" stroke-width="6" />

                    <!-- Active running loop in Cobalt #1554F5 -->
                    <path
                        d="M54 75 H264 C282 75 292 84 292 102 V124 C292 138 282 146 266 146 H112 C94 146 84 136 84 120 V98 C84 85 74 75 54 75 Z"
                        fill="none"
                        stroke="#1554F5"
                        stroke-width="5"
                        stroke-linejoin="round"
                    />

                    <!-- Start Marker (Lime #C6F432 with #101A42 label) -->
                    <rect x="24" y="54" width="56" height="22" rx="6" fill="#C6F432" stroke="#101A42" stroke-width="1.5" />
                    <text x="52" y="69" text-anchor="middle" font-size="11" font-weight="800" fill="#101A42">
                        START
                    </text>

                    <!-- Water Station 1 -->
                    <circle cx="168" cy="75" r="8" fill="#FFFFFF" stroke="#1554F5" stroke-width="2" />
                    <text x="168" y="59" text-anchor="middle" font-size="10" font-weight="700" fill="#101A42">
                        WS 1
                    </text>

                    <!-- Water Station 2 -->
                    <circle cx="292" cy="112" r="8" fill="#FFFFFF" stroke="#1554F5" stroke-width="2" />
                    <text x="266" y="116" text-anchor="middle" font-size="10" font-weight="700" fill="#101A42">
                        WS 2
                    </text>

                    <!-- Finish Marker (Navy #101A42) -->
                    <rect x="92" y="135" width="54" height="22" rx="6" fill="#101A42" />
                    <text x="119" y="150" text-anchor="middle" font-size="11" font-weight="800" fill="#FFFFFF">
                        FINIS
                    </text>
                </svg>

                <div class="route-legend" aria-label="Legenda peta rute">
                    <span class="legend-item">
                        <span class="legend-swatch legend-swatch--start" aria-hidden="true" />
                        Start
                    </span>
                    <span class="legend-item">
                        <span class="legend-swatch legend-swatch--track" aria-hidden="true" />
                        Lintasan
                    </span>
                    <span class="legend-item">
                        <span class="legend-swatch legend-swatch--ws" aria-hidden="true" />
                        Water station
                    </span>
                    <span class="legend-item">
                        <span class="legend-swatch legend-swatch--finish" aria-hidden="true" />
                        Finis
                    </span>
                </div>
            </div>

            <button
                type="button"
                class="btn btn-secondary btn-block"
                :aria-expanded="showTextVersion"
                aria-controls="route-text-panel"
                @click="showTextVersion = !showTextVersion"
            >
                {{ showTextVersion ? 'Sembunyikan versi teks rute' : 'Lihat versi teks rute' }}
            </button>

            <div v-show="showTextVersion" id="route-text-panel" class="surface-subtle-box route-text-box">
                <p class="route-text-p">
                    <strong>Titik kumpul:</strong> {{ meetingPoint }}
                </p>
                <p class="route-text-p">{{ routeSummary }}</p>
            </div>
        </template>

        <template v-else>
            <div class="surface-subtle-box">
                <p class="route-text-p">
                    <strong>Titik kumpul resmi:</strong> {{ meetingPoint }}
                </p>
                <p class="route-text-p meta-text">
                    Peta rute terperinci belum diterbitkan panitia dan akan diperbarui sebelum hari pengambilan race pack.
                </p>
            </div>
        </template>
    </section>
</template>

<style scoped>
.route-card {
    background: var(--surface-app);
    border: 1px solid var(--surface-card-border);
    border-radius: var(--radius-card);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
}

.route-card-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
}

.route-heading-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--brand-navy);
}

.route-heading {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
}

.route-map-frame {
    border: 1px solid var(--surface-card-border);
    border-radius: 12px;
    overflow: hidden;
    background: #f2f5f9;
}

.route-svg {
    display: block;
    width: 100%;
    height: auto;
}

.route-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    padding: 10px 12px;
    background: #ffffff;
    border-top: 1px solid var(--surface-card-border);
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
}

.legend-item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
}

.legend-swatch {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    display: inline-block;
}

.legend-swatch--start {
    background: #c6f432;
    border: 1px solid #101a42;
}

.legend-swatch--track {
    background: #1554f5;
}

.legend-swatch--ws {
    background: #ffffff;
    border: 2px solid #1554f5;
    border-radius: 999px;
}

.legend-swatch--finish {
    background: #101a42;
}

.route-text-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
}

.route-text-p {
    margin: 0;
    font-size: 14px;
    line-height: 1.5;
}
</style>
