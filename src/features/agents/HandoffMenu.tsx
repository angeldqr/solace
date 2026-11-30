import { Menu } from "@base-ui/react/menu";
import { ArrowRightLeft } from "lucide-react";
import { useEffect, useState } from "react";
import { t } from "../../shared/i18n";
import { api, type PaneId } from "../../shared/ipc";
import { current } from "../../shared/session";
import { AgentIcon } from "../../shared/ui/AgentIcon";

export const MENU_ITEM =
  "flex h-8 cursor-default items-center gap-2 rounded-md px-2 text-body text-fg-muted outline-none data-disabled:opacity-50 data-highlighted:bg-hover data-highlighted:text-fg";

/** "Continue in…": hands the agent's work to another installed CLI, beside it. `urgent` when the
 * agent is close to its usage or context limit. */
export function HandoffMenu(props: { pane: PaneId; agent: string; urgent: boolean }) {
  const [installed, setInstalled] = useState<[string, string][]>();
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    api.agentsInstalled().then(setInstalled, () => setInstalled([]));
  }, []);
  const others = installed?.filter(([id]) => id !== props.agent) ?? [];
  return (
    <Menu.Root>
      <Menu.Trigger
        aria-label={t("handoff")}
        title={error ?? (props.urgent ? t("handoffUrgent") : t("handoff"))}
        className={`grid size-6 shrink-0 place-items-center rounded-md transition-[opacity,color] hover:bg-hover hover:text-fg focus-visible:opacity-100 data-popup-open:opacity-100 ${props.urgent ? "text-warning opacity-100" : "text-fg-subtle opacity-0 group-hover:opacity-100"}`}
      >
        <ArrowRightLeft className="size-3.5" aria-hidden />
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner sideOffset={4} align="end" className="z-50">
          <Menu.Popup className="glass min-w-52 rounded-lg border border-line p-1 shadow-black/40 shadow-xl outline-none">
            <div className="px-2 py-1.5 text-fg-subtle text-xs">{t("handoffTitle")}</div>
            {others.length === 0 && (
              <Menu.Item disabled className={MENU_ITEM}>
                {t("noAgentsInstalled")}
              </Menu.Item>
            )}
            {others.map(([id, name]) => (
              <Menu.Item
                key={id}
                className={MENU_ITEM}
                onClick={() => {
                  setError(null);
                  api
                    .agentHandoff(props.pane, id)
                    .then((r) => {
                      // The note can take minutes; the user may be elsewhere by then.
                      if (current().pane === props.pane) void api.paneFocus(r.pane);
                    })
                    .catch((e) => setError(String(e)));
                }}
              >
                <AgentIcon agent={id} className="size-4" />
                {name}
              </Menu.Item>
            ))}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
