Rotating the staging webhook token takes about 5 minutes. Run these steps in order.

1. Create a new token:

```
acme tokens create --env staging --name webhook
```

Copy the token that the command prints. Note the old token's ID for step 5.

2. Store the new token in Secrets Manager:

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

3. Restart the webhook so its pods load the new token:

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to come back.

4. Check the health endpoint. It must return HTTP 200:

```
curl -fsS https://staging.example.com/webhook/health
```

5. Revoke the old token. Do this only after step 4 passes. Revoking it earlier stops the webhook:

```
acme tokens revoke <old-id>
```
