Your build takes 9 minutes for two reasons. I found both in your Dockerfile.

**1. The cache breaks on every build.**
Your Dockerfile runs `COPY . .` before `RUN npm ci`. When any file changes, Docker must run `npm ci` again. This happens even if you only change one line of code.

Fix: copy the package files first, then install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker runs `npm ci` again only when the package files change.

**2. There is no `.dockerignore` file.**
Docker sends your whole folder to the build as "build context". This includes `node_modules`, which is 1.2 GB. Docker uploads it on every build.

Fix: create a file named `.dockerignore` with this line:

```
node_modules
```

**Expected result:**
With both changes, a build with only code changes should take 1 to 2 minutes. I have not measured this. It is my estimate. Please run a build after the changes and check the real time.

I can make both changes for you if you want.
