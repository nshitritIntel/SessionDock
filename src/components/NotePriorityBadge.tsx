import { useTranslation } from "react-i18next";
import type { DeviceNotePriority } from "../api/commands";

const colors: Record<DeviceNotePriority, string> = {
  low: "bg-gray-700", normal: "bg-blue-700", high: "bg-red-700", critical: "bg-purple-800",
};

export function NotePriorityBadge({ priority }: { priority: DeviceNotePriority }) {
  const { t } = useTranslation();
  return <span className={`rounded px-1.5 py-0.5 text-[10px] font-medium text-white ${colors[priority]}`}>{t(`notes.priorities.${priority}`)}</span>;
}