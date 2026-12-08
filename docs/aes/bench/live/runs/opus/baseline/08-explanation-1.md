There are two causes, and both are quick to fix.

**1. `COPY . .` comes before `RUN npm ci`, so the dependency cache never hits.**
Docker caches each layer until one of its inputs changes. Because the whole project is copied first, editing any file invalidates that layer and everything after it. That means `npm ci` reinstalls all dependencies on every build.

Copy only the manifests first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, `npm ci` only reruns when `package.json` or `package-lock.json` changes.

**2. There's no `.dockerignore`, so Docker uploads 1.2 GB of `node_modules` on every build.**
Before any step runs, Docker sends the whole directory to the daemon as build context. That includes your local `node_modules`, which the image never uses because `npm ci` installs its own copy.

Add a `.dockerignore` at the project root:

```
node_modules
```

You could also add things like `.git`, build output, and log files.

**Expected result:** Builds currently take about 9 minutes. With both changes, I'd expect builds where only code changed to take roughly 1–2 minutes. That's an estimate I haven't measured, so time a build after the change to confirm. Builds that change dependencies will still run `npm ci` and take longer.
