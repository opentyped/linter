import { Global } from "@emotion/react";
import { globals } from "./theme";

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { Root } from "./root";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Global styles={globals} />
      <Root />
    </StrictMode>,
  );
}
