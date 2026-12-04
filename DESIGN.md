# Find Your Port — Diseño (Modo Operate)

## Modo
**Operate**: app de escritorio para completar una tarea (identificar y liberar puertos). Scanabilidad, consistencia, expectativas nativas y estados reales superan a la expresión visual.

## Paleta (derivada de identidad de herramienta de desarrollador)
- Fondo: slate-950 (#020617)
- Superficie: slate-900 (#0f172a)
- Bordes: slate-800 (#1e293b)
- Texto primario: slate-100 (#f1f5f9)
- Texto secundario: slate-500 (#64748b)
- Acento (único): blue-500 (#3b82f6) — solo para acciones primarias
- Danger: red-500 (#ef4444) — solo para Kill
- Warning: amber-500 (#f59e0b) — solo para seguridad
- Safe: emerald-500 (#10b981) — solo para seguridad safe

## Tipografía
- Sans: sistema (-apple-system, BlinkMacSystemFont, Segoe UI, Roboto, sans-serif)
- Mono: sistema (Menlo, Monaco, Consolas, monospace) — para puertos, PIDs, rutas
- Sin heading styles para contenido que no es heading
- No uppercase extremo con letter-spacing

## Bordes y Radio
- Bordes: 1px slate-800, solo donde sea necesario
- Radio: 4px en elementos interactivos (botones, inputs), 6px en cards/modals. Nada más.
- Nada de pill everywhere

## Sombras y Glow
- Sin glassmorphism (backdrop-filter solo si es 1 elemento, nunca como carácter)
- Sin glow
- Sin shadow excesivo; al máximo 1 sombra sutil en modal
- Superficies planas por defecto

## Iconografía
- Sin emoji decorativo (eliminar ⚠)
- SVG inline solo cuando tenga relevancia al contenido
- Sin icon library uniforme forzada

## Animaciones (Modo Operate)
- Solo cuando tengan propósito UX escrito
- Ease-out para entrar, ease-in-out para mover en pantalla
- Duración < 300ms (botón 100-160ms, dropdown 150-250ms, modal 200-500ms)
- Respetar prefers-reduced-motion
- Botones: scale(0.97) en :active (160ms ease-out)
- Popovers: transform-origin desde trigger, no center
- Sin ease-in en UI
- Sin endless pulses, sin floating, sin bounce

## Estructura
- No hero, no bento grid, no 3-step "How it works", no "Trusted by", no pricing card
- Layout: header fijo + barra de filtros + tabla principal + drawer/modal sobre capa
- Secciones ganan su lugar por contenido, no por template

## Estados
- Empty: causa + una acción concreta (no ilustración genérica)
- Loading: qué se está cargando + spinner solo si es breve
- Error: qué falló + qué hacer
- Números reales o placeholders honestos (Your Name, email@example.com), nunca John Doe

## Accesibilidad
- Todo interactivo es focusable (Tab funciona)
- ARIA labels en elementos sin texto visible
- Contrast 4.5:1 normal, 3:1 grande
- Color nunca es el único indicador de estado
