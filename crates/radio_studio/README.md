# radio_studio

Desktop studio built on `gpui-kit` 0.11 (Longbridge). It is optional: it is
for the owner to listen, review and edit. It has no pipeline logic of its own
(everything is in `radio_core` and the CLI's library functions), so agents
never need it. Planned views:

- **Coverage**: library tracks with their segment counts and missing parts.
- **Segments**: filter by kind, persona and status; play the clip; approve,
  reject, or edit the text and re-render.
- **Personas**: sheet editor plus voice test (render one line).
- **News**: today and the expiring items, with play counts.
- **Jobs**: render queue, GPU lock, metrics.

Audio preview: rodio + symphonia (libopus adapter), off the UI thread.
