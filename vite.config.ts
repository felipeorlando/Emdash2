import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { resolve } from 'path';

export default defineConfig(({ command, mode }) => {
  const isWebTarget = mode === 'web';
  const webServerTarget = process.env.EMDASH_WEB_DEV_SERVER ?? 'http://127.0.0.1:8787';

  return {
    // Use relative asset paths in desktop production so file:// loads work from DMG/app bundle.
    // The browser target keeps absolute paths for reverse proxies and static hosting.
    base: command === 'build' ? (isWebTarget ? '/' : './') : '/',
    plugins: [react()],
    root: './src/renderer',
    define: {
      'import.meta.env.VITE_EMDASH_TARGET': JSON.stringify(isWebTarget ? 'web' : 'desktop'),
    },
    test: {
      dir: '.',
      environment: 'node',
      include: ['src/**/*.test.ts'],
    },
    build: {
      outDir: isWebTarget ? '../../dist/web' : '../../dist/renderer',
      emptyOutDir: true,
    },
    resolve: {
      alias: {
        '@': resolve(__dirname, './src/renderer'),
        '@shared': resolve(__dirname, './src/shared'),
        '#types': resolve(__dirname, './src/types'),
      },
    },
    server: {
      host: '0.0.0.0',
      port: 3000,
      proxy: isWebTarget
        ? {
            '/rpc': {
              target: webServerTarget,
              changeOrigin: true,
            },
            '/ws': {
              target: webServerTarget,
              ws: true,
              changeOrigin: true,
            },
            '/health': {
              target: webServerTarget,
              changeOrigin: true,
            },
          }
        : undefined,
    },
  };
});
