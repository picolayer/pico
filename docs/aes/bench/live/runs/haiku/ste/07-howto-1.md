Rotating the staging webhook token takes about 5 minutes. Do the steps in this order.

**Step 1: Create the new token.**

Run this command:

```
acme tokens create --env staging --name webhook
```

**Step 2: Store the new token.**

Replace `<new-token>` with the new token from step 1. Run this command:

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

**Step 3: Restart the webhook.**

Run this command:

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to start again.

**Step 4: Check the webhook health.**

Wait 2 minutes after step 3. Then run this command:

```
curl -fsS https://staging.example.com/webhook/health
```

The command must succeed and return HTTP 200.

**Step 5: Revoke the old token.**

Do not revoke the old token until step 4 passes. If you revoke it too early, the webhook stops working.

Replace `<old-id>` with the ID of the old token. Run this command:

```
acme tokens revoke <old-id>
```
