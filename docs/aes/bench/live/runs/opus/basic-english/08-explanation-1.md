Your build takes 9 minutes, and I see two reasons for it.

**1. The order of the steps in the Dockerfile**

The Dockerfile has `COPY . .` before `RUN npm ci`. Docker keeps every layer in its cache. But when any file in the folder has a change, the `COPY . .` layer is new, and so every layer after it is new. This means `npm ci` goes again from the start on every build, even when your packages have no change.

Put the package files in first, do `npm ci`, and only then put in the rest of the code:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker will keep the `npm ci` layer in its cache till there is a change in `package.json` or `package-lock.json`.

**2. There is no `.dockerignore` file**

Without this file, Docker sends all of the folder to the build as build context. In that folder is `node_modules`, which is 1.2 GB, and Docker sends it on every build. Make a `.dockerignore` file in the top folder with this line in it:

```
node_modules
```

**What may come of it**

With these two changes, a build where only the code is different may take 1 to 2 minutes. But I have not made a test of this. It is only my view of what will come. Do a build after the changes and see the time for yourself.
