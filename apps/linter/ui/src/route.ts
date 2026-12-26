import { useEffect, useState } from "react";
function route() {
  const hash = location.hash.slice(1);
  if (hash && !hash.startsWith("/")) return ["layers", hash];
  return hash.slice(1).split("/");
}
export function decode(value: string) {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

export function useRoute() {
  const [[section, raw = ""], navigate] = useState(route);
  useEffect(() => {
    const change = () => {
      navigate(route());
    };
    window.addEventListener("hashchange", change);
    return () => {
      window.removeEventListener("hashchange", change);
    };
  }, []);
  return [section, raw] as const;
}
