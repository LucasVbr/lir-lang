import {serve} from '@hono/node-server';
import {app} from './app.ts';

const port = Number(process.env.PORT ?? 3000);

serve({fetch: app.fetch, port}, () => console.log(`http://localhost:${port}${process.env.BASE_PATH ?? ''}/`));

// As the first process of a container, Node.js would ignore these signals
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => process.exit(0));
