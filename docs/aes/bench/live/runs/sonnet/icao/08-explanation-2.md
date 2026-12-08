USER, ASSISTANT. DOCKER BUILD SLOW. BUILD TIME 9 MINUTES. TWO CAUSES FOUND.

1. `COPY . .` is before `RUN npm ci`.
   Any file change invalidates the layer cache.
   `npm ci` runs on every build.
   Fix, in this order:
   `COPY package.json package-lock.json ./`
   `RUN npm ci`
   `COPY . .`

2. No `.dockerignore`.
   Docker uploads `node_modules` (1.2 GB) as build context on every build.
   Fix: create `.dockerignore` containing `node_modules`.

3. Estimate with both fixes: code-only build 1 to 2 minutes.
   NOT MEASURED.

CONFIRM, apply both changes?
