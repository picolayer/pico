Your build takes 9 minutes because of two problems in the Dockerfile: it copies all files before it installs packages, and there is no `.dockerignore`.

1. `COPY . .` runs before `RUN npm ci`. Any file change invalidates the layer cache, so `npm ci` runs again on every build. Change the order to this:

   ```dockerfile
   COPY package.json package-lock.json ./
   RUN npm ci
   COPY . .
   ```

   Docker then reuses the `npm ci` layer until `package.json` or `package-lock.json` changes.

2. Without a `.dockerignore`, Docker uploads `node_modules` (1.2 GB) as build context on every build. Create a `.dockerignore` file in the project root with this line:

   ```
   node_modules
   ```

I expect code-only builds to take 1 to 2 minutes with both changes. Not verified: I have not run the build or measured it.
