To replace the API token for the staging webhook, do these steps in order. The procedure takes about 5 minutes.

**Step 1: Create the new token**

Run this command:

```
acme tokens create --env staging --name webhook
```

Copy the new token. You need it in step 2.

**Step 2: Store the new token**

Do not show the new token to other persons. A person with the token can access the webhook.

Replace `<new-token>` with the token from step 1. Run this command:

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

**Step 3: Restart the webhook**

Run this command:

```
kubectl rollout restart deploy/webhook -n staging
```

Wait 1 to 2 minutes for the pods to start.

**Step 4: Check the webhook health**

Run this command:

```
curl -fsS https://staging.example.com/webhook/health
```

The health check must return 200. If it does not, stop here. Do not go to step 5.

**Step 5: Revoke the old token**

Do not revoke the old token before step 4 passes. If you revoke it first, the webhook stops working.

Replace `<old-id>` with the ID of the old token. Run this command:

```
acme tokens revoke <old-id>
```
