The build is slow for two main reasons.

**1. npm ci runs on every build.** Your Dockerfile has `COPY . .` before `RUN npm ci`. Docker saves each step and uses the saved step again only when nothing before it has changed. `COPY . .` copies all your files, so when any file is different, Docker must run the later steps again. That includes `npm ci`, which is the slow part, even if you only changed one line of code.

**2. Docker receives node_modules every time.** You have no `.dockerignore` file. So Docker sends the whole project folder to the builder, including `node_modules`, which is 1.2 GB. This happens on every build, even when nothing in that folder has changed.

**How to make it better:**

First, copy only the package files, run `npm ci`, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when `package.json` or `package-lock.json` is different from last time.

Second, create a file named `.dockerignore` in the same folder as the Dockerfile, with this line:

```
node_modules
```

This stops the 1.2 GB folder from being sent to Docker. The container will install its own copy during `npm ci`, so the local copy is not needed.

With both changes, builds that only change code should take about 1 to 2 minutes. I have not tested this, so please see how long your next build takes. I can make these changes to your files if you say so.
