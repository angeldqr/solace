# Agentes y sus estados

Solace reconoce el agente que corre en cada panel y te muestra su estado:

| Estado          | Qué significa                                                          |
| --------------- | ---------------------------------------------------------------------- |
| **Trabajando**  | Está pensando o ejecutando algo.                                       |
| **Te necesita** | Espera tu respuesta: un permiso, una pregunta o confiar en la carpeta. |
| **Terminó**     | Acabó su turno y no lo has mirado todavía.                             |
| **Inactivo**    | Espera tu próximo mensaje.                                             |

## Avisos

Si un agente que **no estás mirando** te necesita o termina, Solace:

- muestra una notificación de Windows;
- hace parpadear su botón en la barra de tareas;
- **suena** (puedes elegir los sonidos y el volumen en _Ajustes > General > Notificaciones_).

## Contexto

El anillo junto a cada agente indica **cuánto de su ventana de contexto lleva usada** (por ejemplo, 45 % de 200k). Pasa el ratón para ver el modelo. Cuando se llena, el agente suele resumir o compactar la conversación, y pierde detalles.

- Después de `/compact` en Claude Code, el anillo muestra **—** hasta la siguiente respuesta. Si escribes `/context`, Solace lo lee al instante.
- Si un agente pasa del 90 % de contexto (o Claude del 95 % de su límite de 5 horas), su botón **⇄ Continuar en…** se resalta. Lee _Revisión, relevo y verificación_.

## Uso

El medidor de arriba muestra los límites del plan de **Claude, Codex, Antigravity, Kimi Code y OpenCode Go**, cuándo se reinician, los tokens de hoy de Claude y las sesiones activas. El anillo sigue al agente que estás mirando; con varios proveedores, elige uno con los iconos del popover. Un clic en una sesión te lleva a su panel.
