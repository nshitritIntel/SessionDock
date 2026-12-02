import { useEffect, useState } from "react";
import { nativeInvoke } from "../api/native";
import type { BuildInfo } from "../utils/buildInfo";

export function useBuildInfo() {
  const [buildInfo, setBuildInfo] = useState<BuildInfo | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;

    void nativeInvoke<BuildInfo>("get_build_info")
      .then((info) => {
        if (!cancelled) setBuildInfo(info);
      })
      .catch(() => undefined)
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return { buildInfo, loading };
}
