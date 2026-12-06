/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_SESSIONDOCK_EDITION?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}