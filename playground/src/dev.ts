// Builds the playground and serves it, for development only: online, nginx
// serves the files that build.ts writes, with the same headers.
import {serve} from '@hono/node-server';
import {serveStatic} from '@hono/node-server/serve-static';
import {Hono} from 'hono';
import {build, dist} from './build.ts';

build();

const app = new Hono();
app.use(async (c, next) => {
  await next();
  c.header('Cross-Origin-Opener-Policy', 'same-origin');
  c.header('Cross-Origin-Embedder-Policy', 'require-corp');
  c.header('Cache-Control', 'no-cache');
});
app.use(serveStatic({root: dist}));

const port = Number(process.env.PORT ?? 3000);
serve({fetch: app.fetch, port}, () => console.log(`http://localhost:${port}/`));
