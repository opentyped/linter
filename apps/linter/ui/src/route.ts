import { useLocation, useNavigate, useMatch } from "react-router";

function decode(value: string) {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

export function useRoute() {
  const { pathname, state } = useLocation() as { pathname: string; state: unknown };
  const match = useMatch("/:section/*");
  const hash = window.location.hash.slice(1);
  const legacy = hash && !hash.startsWith("/");
  const section = legacy ? "layers" : match?.params.section;
  const raw = legacy ? hash : pathname.split("/").slice(2).join("/");
  return { section, detail: decode(raw), session: typeof state === "string" ? state : pathname };
}

// Keep the editor mounted when it updates its own selection.
export function useReplace() {
  const navigate = useNavigate();
  const { pathname, state } = useLocation() as { pathname: string; state: unknown };
  const hash = window.location.hash;
  return (path: string) => {
    if (window.location.hash !== hash || path === pathname) return;
    void navigate(path, { replace: true, state: typeof state === "string" ? state : pathname });
  };
}
