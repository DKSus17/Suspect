# Opciones del motor en v1.0beta

Todas las filas de `settings.ini`, en su orden. Se genera de `engine/scripts/default-settings.ini` y `engine/locales/es.json`.
«Al momento» se aplica jugando; «Reinicio», al volver a arrancar el juego. «Archivo»: se lee y se conserva, pero F10 no la enseña.

Respecto a la 1.0.0 no se ha quitado ninguna. Las añadidas llevan «nueva».


## [picture]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `language` | Idioma | en, es | Al momento | `BOGDY_LANGUAGE` |
| `picture_mode` | Modo de imagen | series-s-upscaled, series-s, 1080p-to-1440p, 1080p-upscaled, native-1440p, series-x | Reinicio | `VICTORY_PICTURE_MODE` |
| `resolution` | Resolución | 5120x1440, 3840x2400, 3840x2160, 3840x1600, 3440x1440, 2560x1600, 2560x1440, 2560x1080, ... | Reinicio | `BOGDY_RESOLUTION` |
| `ultrawide` | Ultrapanorámico | auto, on, off | Reinicio | `BOGDY_ULTRAWIDE` |
| `display_mode` | Modo de ventana | borderless, windowed | Al momento | `BOGDY_DISPLAY_MODE` |
| `hdr` | HDR10 | auto, off, on | Reinicio | `BOGDY_HDR` |
| `frame_rate` | Límite de FPS | 20, 30, 40, 60, 120, unlimited | Al momento | `BOGDY_FRAME_RATE` |
| `vsync` | V-Sync | off, on | Reinicio | `BOGDY_VSYNC` |
| `upscaler` | Escalador | off, dlss, fsr, xess | Al momento | `BOGDY_UPSCALER` |
| `upscaler_mode` | Modo del escalador | native, ultra quality, quality, balanced, performance, ultra performance | Al momento | `BOGDY_UPSCALER_SCALE` |
| `upscaler_sharpening` | Nitidez del escalador | off, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1 | Al momento | `BOGDY_SHARPENING` |
| `upscaler_sharpener` | Filtro de nitidez de DLSS | rcas, cas | Al momento | `BOGDY_SHARPENER` |
| `ray_reconstruction` | Ray Reconstruction | off, on | Al momento | `BOGDY_RR` |
| `neural_rendering` | Neural Rendering (DLSS 5) | off, on | Al momento |  |
| `neural_rendering_scale` | Resolución de Neural Rendering | 100%, 75%, 50% | Al momento |  |
| `frame_generation` | Generación de fotogramas | off, 2x, 3x, 4x, 6x | Al momento | `BOGDY_FRAME_GENERATION` |
| `frame_generator` | Generador de fotogramas | dlss, fsr, ... | Reinicio | `BOGDY_FRAME_GENERATOR` |
| `reflex` | NVIDIA Reflex | off, on, boost | Al momento | `BOGDY_REFLEX` |
| `dlss_preset` | Preset de DLSS | J, K, L, M | Reinicio | `BOGDY_DLSS_PRESET` |
| `exposure` | Exposición (EV) | -2.0, -1.5, -1.0, -0.75, -0.5, -0.25, 0.0, +0.25, +0.5, +0.75, +1.0, +1.5, +2.0 | Al momento | `BOGDY_EXPOSURE` |
| `fps_mode` | Modo FPS | off, on, max | Reinicio | `BOGDY_FPS_MODE` |
| `nvapi_cvv` | VRAM visible para la CPU | off, on | Reinicio | `BOGDY_CVV` |
| `texture_detail` | Detalle de texturas | full, 1 level down, 2 levels down | Al momento | `BOGDY_TEXTURE_DETAIL` |
| `depth_of_field` | Profundidad de campo | off, on | Reinicio | `BOGDY_DEPTH_OF_FIELD` |
| `first_person` | Vista en primera persona | off, on | Al momento | `BOGDY_FIRST_PERSON` |
| `first_person_fov` | Campo de visión en 1.ª persona | 70 to 120 | Al momento |  |
| `vignette` | Viñeta | off, on | Reinicio | `BOGDY_VIGNETTE` |
| `aim_vignette` | Viñeta al apuntar y correr | off, on | Reinicio | `BOGDY_AIM_VIGNETTE` |
| `weather_fix` | Corrección del tiempo dinámico | off, on | Reinicio | `BOGDY_WEATHER_FIX` |
| `discord_presence` | Discord Rich Presence | off, on | Al momento | `VICTORY_DISCORD_PRESENCE` |
| `skip_intro` | Saltar vídeos de introducción | off, on | Reinicio | `VICTORY_SKIP_INTRO` |
| `dark_edges` | Bordes oscuros | off, on | Reinicio | `BOGDY_DARK_EDGES` |
| `heat_haze` | Calima | off, on | Reinicio | `BOGDY_HEAT_HAZE` |
| `draw_scale` | Distancia de dibujado | 20%, 30%, 40%, 50%, 60%, 70%, 80%, 90%, 100%, 125%, 150% | Al momento | `BOGDY_DRAW_SCALE` |
| `crowd_density` | Densidad de peatones | 0%, 10%, 25%, 40%, 50%, 65%, 75%, 85%, 100%, 125%, 150% | Al momento | `BOGDY_CROWD_DENSITY` |
| `traffic_density` | Densidad de tráfico | 0%, 10%, 25%, 40%, 50%, 65%, 75%, 85%, 100%, 125%, 150% | Al momento | `BOGDY_TRAFFIC_DENSITY` |
| `scaling_mode` | Escala de render nativa | 1/1, 1/2, 2/3, 3/4, 4/5, 5/6, 7/8, 9/10, 11/12, 14/15, 29/30 | Al momento |  |
| `taa` | taa (archivo) | 0, 1, 2 | Al momento |  |
| `motion_blur` | Desenfoque de movimiento | off, on | Al momento |  |
| `motion_blur_limit` | Límite del desenfoque | 4, 8, 12, 16, 24, 32 | Al momento |  |
| `motion_blur_scale` | Fuerza del desenfoque | 0.25, 0.5, 0.75, 1, 1.5, 2 | Al momento |  |
| `gamma` | Gamma | 0 to 30 | Al momento |  |
| `sync_interval` | sync_interval (archivo) | 1, 2, 3, 4 | Al momento |  |
| `panel_scale` | Tamaño del panel F9 | 75%, 100%, 125%, 150%, 200% | Al momento | `BOGDY_PANEL_SCALE` |
| `ray_tracing` | Preset de trazado de rayos | off, lite, full | Reinicio | `BOGDY_RT_PRESET` |

## [textures]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `anisotropy` | Filtrado anisotrópico | 2x, 4x, 8x, 16x | Reinicio | `BOGDY_ANISOTROPY` |
| `lod_scale` | Distancia de detalle | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_lod` | Texturas lejanas | 0.5, 1, 1.5, 2, 3, 4, 8 | Al momento |  |
| `manual_mip_bias` | Ajuste del nivel de textura | -2, -1, -0.5, 0, 0.5, 1 | Al momento |  |

## [ray_tracing]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `host_ray_tracing` | Trazado de rayos (motor) | hardware, off | Reinicio | `BOGDY_RT` |
| `bvh_quality` | Calidad de las estructuras | low, medium, high, ultra | Al momento |  |
| `rt_directional_shadows` | Sombras del sol con trazado | low, medium, high, ultra | Al momento |  |
| `rt_local_shadows` | Sombras locales con trazado | low, medium, high, ultra | Al momento |  |
| `rt_lod_light_shadows` | Luces lejanas con trazado | off, on | Al momento |  |
| `rt_dynamic_shadows` | Sombras móviles con trazado | off, on | Al momento |  |

## [controller]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `ds_triggers` | Gatillos de DualSense | on, off, auto | Reinicio | `BOGDY_DS_TRIGGERS` |
| `ds_haptics` | Háptica de DualSense | auto, on, off | Reinicio | `BOGDY_DS_HAPTICS` |
| `ds_lightbar` | Barra de luz de DualSense | blue, red, amber, magenta, white, off | Reinicio | `BOGDY_DS_LIGHTBAR` |
| `ds_strength_left` | Fuerza del gatillo izquierdo | strong, medium, weak, off | Al momento | `BOGDY_DS_TRIGGER_STRENGTH_L` |
| `ds_strength_right` | Fuerza del gatillo derecho | medium, strong, weak, off | Al momento | `BOGDY_DS_TRIGGER_STRENGTH_R` |
| `pad_a` | Mando: A | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_A` |
| `pad_b` | Mando: B | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_B` |
| `pad_x` | Mando: X | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_X` |
| `pad_y` | Mando: Y | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_Y` |
| `pad_lb` | Mando: LB | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_LB` |
| `pad_rb` | Mando: RB | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_RB` |
| `pad_ls` | Mando: clic del stick izquierdo | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_LS` |
| `pad_rs` | Mando: clic del stick derecho | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_RS` |
| `pad_view` | Mando: Vista | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_VIEW` |
| `pad_menu` | Mando: Menú | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_MENU` |
| `pad_up` | Mando: cruceta arriba | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_UP` |
| `pad_down` | Mando: cruceta abajo | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_DOWN` |
| `pad_left` | Mando: cruceta izquierda | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_LEFT` |
| `pad_right` | Mando: cruceta derecha | A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right | Al momento | `VICTORY_PAD_RIGHT` |

## [monitor]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `monitor` | Monitor de rendimiento (nueva) | off, compact, advanced, developer | Al momento | `BOGDY_PERF_OVERLAY` |
| `monitor_corner` | Esquina del monitor (nueva) | top left, top right, bottom left, bottom right | Al momento | `BOGDY_MONITOR_CORNER` |
| `monitor_opacity` | Fondo del monitor (nueva) | 50%, 60%, 70%, 85%, 95%, 100% | Al momento | `BOGDY_MONITOR_OPACITY` |
| `monitor_gpu` | Mostrar la GPU (nueva) | off, on | Al momento | `BOGDY_MONITOR_GPU` |
| `monitor_cpu` | Mostrar la CPU (nueva) | off, on | Al momento | `BOGDY_MONITOR_CPU` |
| `monitor_memory` | Mostrar la memoria (nueva) | off, on | Al momento | `BOGDY_MONITOR_MEMORY` |
| `monitor_sensors` | Mostrar los sensores (nueva) | off, on | Al momento | `BOGDY_MONITOR_SENSORS` |
| `monitor_graph` | Mostrar la gráfica (nueva) | off, on | Al momento | `BOGDY_MONITOR_GRAPH` |
| `monitor_modes` | Mostrar las opciones activas (nueva) | off, on | Al momento | `BOGDY_MONITOR_MODES` |
| `monitor_key` | Tecla del monitor (nueva) | F1, F2, F3, F4, F9, F10, F11, Insert, Home | Al momento | `BOGDY_MONITOR_KEY` |
| `menu_key` | Tecla del menú (nueva) | F1, F2, F3, F4, F9, F10, F11, Insert, Home | Al momento | `BOGDY_MENU_KEY` |
| `vram_zones` | Gestión de VRAM por zonas (nueva) | off, standard, early, late | Al momento | `BOGDY_VRAM_ZONES` |
| `texture_thinning` | Reducción automática de texturas (nueva) | off, on | Al momento | `BOGDY_TEXTURE_THINNING` |

## [untested]

| Clave | Nombre en F10 | Valores | Cuándo | Variable |
|---|---|---|---|---|
| `directional_shadow_quality` | Calidad de las sombras del sol | low, medium, high, ultra | Al momento |  |
| `global_illumination_quality` | Iluminación global | low, medium, high, ultra | Al momento |  |
| `lighting_quality` | Calidad de la iluminación | low, medium, high, ultra | Al momento |  |
| `local_shadow_quality` | Calidad de las sombras locales | low, medium, high, ultra | Al momento |  |
| `mirror_quality` | Calidad de los espejos | low, medium, high, ultra | Al momento |  |
| `particle_quality` | Calidad de las partículas | low, medium, high, ultra | Al momento |  |
| `reflection_quality` | Calidad de los reflejos | low, medium, high, ultra | Reinicio |  |
| `subsurface_scatter_quality` | Dispersión bajo la piel | low, medium, high, ultra | Al momento |  |
| `tessellation` | Teselación | low, medium, high, ultra | Al momento |  |
| `volumetrics_quality` | Calidad volumétrica | low, medium, high, ultra | Al momento |  |
| `water_quality` | Calidad del agua | low, medium, high, ultra | Al momento |  |
| `async_compute_enabled` | Cómputo asíncrono | off, on | Al momento |  |
| `alpha_transmission` | Luz por superficies finas | low, medium, high, ultra | Al momento |  |
| `damage_models_enabled` | Modelos de daño | off, on | Al momento |  |
| `decal_quality` | Calidad de las calcomanías | low, medium, high, ultra | Al momento |  |
| `decoration_resolution_shift` | Resolución de decoración | 0, 1, 2, 3 | Al momento |  |
| `deepsurface_quality` | Superficies profundas | low, medium, high, ultra | Al momento |  |
| `directional_screen_space_shadow_quality` | Sombras del sol en pantalla | 0, 1, 2, 3 | Al momento |  |
| `fur_display_quality` | Calidad del pelaje | low, medium, high, ultra | Al momento |  |
| `grass_lod` | Distancia del detalle de hierba | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `hair_gpu_memory_budget` | Memoria del pelo | low, medium, high, ultra | Al momento |  |
| `hair_simulation_quality` | Simulación del pelo | low, medium, high, ultra | Al momento |  |
| `tex_lod_scale_global` | Distancia de textura, todas | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_mat_high` | Distancia de textura, mat. alta | 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 1 | Al momento |  |
| `tex_lod_scale_mat_med` | Distancia textura, mat. media | 0.125, 0.25, 0.375, 0.5, 0.75, 1, 2 | Al momento |  |
| `tex_lod_scale_mat_low` | Distancia de textura, mat. baja | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_buildings` | Distancia de textura, edificios | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_objects` | Distancia de textura, objetos | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_hd` | Distancia textura, HD | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_orphan_hd` | Distancia de textura, HD suelto | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 | Al momento |  |
| `tex_lod_scale_slod1` | Distancia de textura, lejos 1 | 1, 2, 3, 4, 6, 8, 16 | Al momento |  |
| `tex_lod_scale_slod2` | Distancia de textura, lejos 2 | 2, 4, 6, 8, 12, 16, 32 | Al momento |  |
| `tex_lod_scale_slod3` | Distancia de textura, lejos 3 | 4, 8, 12, 16, 24, 32, 64 | Al momento |  |
| `tex_lod_scale_slod4` | Distancia de textura, lejos 4 | 8, 16, 24, 32, 48, 64, 128 | Al momento |  |
| `small_cull_threshold` | Descarte de objetos pequeños | 0, 0.5, 1, 2, 4 | Al momento |  |
| `max_tex_upgrades_per_frame` | Mejoras de textura | 1, 2, 5, 10, 20, 40 | Al momento |  |
| `texture_streaming_quality` | Streaming de texturas | low, medium, high, ultra | Al momento |  |
| `lens_flares_screen_res_div_exponent` | Resolución de los destellos | 0 to 4 | Al momento |  |
| `ped_max_texture_quality` | Textura máxima de personas | low, medium, high, ultra | Al momento |  |
| `ped_prop_max_texture_quality` | Textura de accesorios | low, medium, high, ultra | Al momento |  |
| `pom_quality` | Calidad del relieve | low, medium, high, ultra | Al momento |  |
| `shadow_alpha_shadow_quality` | Sombras transparentes | low, medium, high, ultra | Al momento |  |
| `shadow_alpha_tinted_shadows` | Sombras tintadas transparentes | off, on | Al momento |  |
| `shadow_grass_shadows` | Sombras de hierba | low, medium, high, ultra | Al momento |  |
| `shadow_long_shadows` | Sombras largas | off, on | Al momento |  |
| `shadow_particle_shadows` | Sombras de partículas | off, on | Al momento |  |
| `shadow_soft_shadows` | Sombras suaves | low, medium, high, ultra | Al momento |  |
| `ssro_sample_count` | Muestras en pantalla | 1, 2, 4, 8 | Al momento |  |
| `transfer_queues_enabled` | Colas de transferencia | off, on | Al momento |  |
| `tree_quality` | Calidad de los árboles | low, medium, high, ultra | Al momento |  |
| `tree_tessellation_enabled` | Teselación de árboles | off, on | Al momento |  |
| `imposter_quality` | Calidad de impostores | low, medium, high, ultra | Al momento |  |
| `vehicle_lod_bias` | Ajuste de detalle de vehículos | -1, -0.5, 0, 0.5, 1 | Al momento |  |
| `vehicle_max_texture_quality` | Textura máxima de vehículos | low, medium, high, ultra | Al momento |  |
| `vehicle_hd_count` | Vehículos en alto detalle | 0, 1, 2, 3, 4, 6, 8 | Al momento |  |
| `volumetrics_lighting_quality` | Luz volumétrica | low, medium, high, ultra | Al momento |  |
| `volumetrics_raymarch_resolution_unclamped` | Volumétricos completos | off, on | Al momento |  |
| `water_lighting_quality` | Calidad de iluminación del agua | low, medium, high, ultra | Al momento |  |
| `water_reflection_res_x` | Anchura del reflejo del agua | 256, 512, 1024, 2048 | Al momento |  |
| `water_reflection_res_y` | Altura del reflejo del agua | 128, 256, 512, 1024 | Al momento |  |
| `water_reflection_ssr` | Reflejos del agua en pantalla | off, on | Al momento |  |
| `water_simulation_quality` | Simulación del agua | low, medium, high, ultra | Al momento |  |
| `water_surface_wave_sim_quality` | Simulación de olas del agua | low, medium, high, ultra | Al momento |  |
| `water_tessellation_quality` | Teselación del agua | low, medium, high, ultra | Al momento |  |
| `weapon_max_texture_quality` | Textura máxima de armas | low, medium, high, ultra | Al momento |  |
| `world_height_shadow_quality` | Sombras del terreno | 0, 1, 2, 3 | Al momento |  |
| `map_msaa` | Multimuestreo del mapa | off, on | Al momento |  |
| `vrs_enabled` | Sombreado de tasa variable | off, on | Al momento |  |
| `timecycle_quality` | Calidad de la hora del día | low, medium, high, ultra | Al momento |  |
