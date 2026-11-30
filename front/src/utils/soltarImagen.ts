// Arrastrar y soltar imágenes para cambiar la foto de un producto
// (tabla de productos, formulario y tarjetas de nueva venta).
import axios from 'axios';
import { api, mensajeError } from '@/boot/axios';

const MAX_MB = 10; // igual que el back (archivos::MAX_SUBIDA_MB)

// ¿Lo que se está arrastrando puede ser una imagen? (archivo o imagen de otra página)
export function arrastraImagen(e: DragEvent): boolean {
  const tipos = Array.from(e.dataTransfer?.types ?? []);
  return tipos.includes('Files') || tipos.includes('text/uri-list');
}

// La imagen soltada. Lanza un Error con un mensaje para el usuario si no sirve.
export async function imagenSoltada(e: DragEvent): Promise<File> {
  let archivo: File | null = e.dataTransfer?.files?.[0] ?? null;
  if (!archivo) {
    // Imagen arrastrada desde otra página: se intenta descargar
    const url = e.dataTransfer?.getData('text/uri-list').split('\n')[0]?.trim();
    if (!url) throw new Error('No se soltó ninguna imagen');
    try {
      const r = await fetch(url);
      if (!r.ok) throw new Error();
      const blob = await r.blob();
      archivo = new File([blob], 'imagen', { type: blob.type });
    } catch {
      throw new Error(
        'No se pudo traer esa imagen desde la página. Guárdala en tu computadora y arrástrala desde ahí.',
      );
    }
  }
  if (!archivo.type.startsWith('image/')) throw new Error('El archivo no es una imagen');
  if (archivo.size > MAX_MB * 1024 * 1024) throw new Error(`La imagen pesa más de ${MAX_MB} MB`);
  return archivo;
}

// Sube la foto del producto y devuelve el nombre del archivo guardado
export async function subirFotoProducto(productoId: number, archivo: File): Promise<string> {
  const fd = new FormData();
  fd.append('imagen', archivo, archivo.name || 'imagen');
  const { data } = await api.post<{ imagen: string }>(`/productos/${productoId}/imagen`, fd);
  return data.imagen;
}

// Mensaje para el usuario: error del servidor o de la imagen soltada
export function errorFoto(error: unknown): string {
  if (axios.isAxiosError(error)) return mensajeError(error, 'No se pudo subir la foto');
  return error instanceof Error ? error.message : 'No se pudo subir la foto';
}
