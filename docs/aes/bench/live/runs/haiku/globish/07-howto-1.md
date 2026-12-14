To rotate the staging webhook token, follow these steps. It takes about 5 minutes.

1. Create a new token:

```
acme tokens create --env staging --name webhook
```

Copy the new token value from the output. You need it in step 2.

2. Store the new token in the secret:

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

Replace `<new-token>` with the value you copied.

3. Restart the webhook:

```
kubectl rollout restart deploy/webhook -n staging
```

Wait 1 to 2 minutes. The restart replaces the running copies of the webhook, called pods.

4. Check that the webhook is healthy:

```
curl -fsS https://staging.example.com/webhook/health
```

The check must return status code 200. Do not continue until you see 200.

5. Revoke the old token:

```
acme tokens revoke <old-id>
```

Replace `<old-id>` with the id of the old token.

Important: Run step 5 only after step 4 passes. If you revoke the old token first, the webhook stops working.
