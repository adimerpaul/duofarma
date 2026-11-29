/**
 * Variables de los archivos .env expuestas al front (prefijo VITE_)
 * https://quasar.dev/quasar-cli-vite/handling-import-meta-env#type-inference
 */
interface ImportMetaEnv {
  readonly VITE_API_BACK: string;
  readonly VITE_VERSION: string;
}
