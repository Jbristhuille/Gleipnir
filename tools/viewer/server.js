import path from 'node:path';

const HOST = '127.0.0.1';
const PORT = Number(process.env.PORT ?? 4680);
const root = path.resolve(import.meta.dirname, '../..');

let createApp;
try {
  ({ createApp } = await import('./src/app.js'));
} catch (error) {
  if (error.code !== 'ERR_MODULE_NOT_FOUND') throw error;
  console.error('Dependencies are missing: run "npm install" in tools/viewer first.');
  process.exit(1);
}

const server = createApp(root);
server.on('error', (error) => {
  if (error.code !== 'EADDRINUSE') throw error;
  console.error(`Port ${PORT} is already in use: the viewer may already be running at http://${HOST}:${PORT}`);
  process.exit(1);
});
server.listen(PORT, HOST, () => {
  console.log(`Viewer ready: http://${HOST}:${server.address().port}`);
});
