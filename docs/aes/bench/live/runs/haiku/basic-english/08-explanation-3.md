The build is slow for two main reasons.

**1. The npm install runs on every build.** Your Dockerfile has `COPY . .` before `RUN npm ci`. Docker keeps each step as a layer and uses it again when nothing has changed. But `COPY . .` brings in all your files, so any code change makes Docker run `npm ci` again. That step takes most of the nine minutes.

Change the order so the package files come first:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when the package files change.

**2. Docker sends node_modules every time.** You have no `.dockerignore` file, so Docker sends the whole folder to the build, including `node_modules` (1.2 GB). Put in a file called `.dockerignore` with this line:

```
node_modules
```

With both changes, a build after a code-only change should take one to two minutes. I have not tested this. Run the build again and see the time.
