Rotating the token takes about 5 minutes. Run the steps in order.

**Step 1. Create a new token.**

```
acme tokens create --env staging --name webhook
```

Copy the new token value. You need it in step 2.

**Step 2. Store the new token.**

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

Replace `<new-token>` with the value from step 1.

**Step 3. Restart the webhook.**

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to restart. Wait until they finish.

**Step 4. Check the webhook.**

```
curl -fsS https://staging.example.com/webhook/health
```

The check must return 200. If it does not return 200, stop here. Do not run step 5.

**Step 5. Revoke the old token.**

```
acme tokens revoke <old-id>
```

Replace `<old-id>` with the ID of the old token. Run this step only after step 4 passes. If you revoke the old token too early, the webhook stops working.
