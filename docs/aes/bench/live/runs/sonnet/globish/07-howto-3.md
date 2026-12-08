To rotate the staging webhook token, follow these 5 steps. The work takes about 5 minutes.

1. Make a new token:
   ```
   acme tokens create --env staging --name webhook
   ```
   Save the new token and the id of the old token. You need the old id in step 5.

2. Store the new token in the secret store:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
   Replace `<new-token>` with the token from step 1.

3. Restart the webhook:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back. Wait for them.

4. Check that the webhook works:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   The answer must be status 200. If it is not, do not go to step 5.

5. Revoke the old token:
   ```
   acme tokens revoke <old-id>
   ```
   Do this only after step 4 passes. If you revoke the old token too early, the webhook stops working.
