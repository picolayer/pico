To replace the API token for the staging webhook, do the steps that follow. The procedure takes approximately 5 minutes. You must know the ID of the old token for step 5.

1. Make a new token:

   ```
   acme tokens create --env staging --name webhook
   ```

2. Put the new token in AWS Secrets Manager. Replace `<new-token>` with the token from step 1:

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment:

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

4. Wait 1 to 2 minutes until the pods are available again.

5. Do a check of the webhook health:

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

6. Make sure that the check gives the status 200.

**WARNING: Do not revoke the old token before the health check in step 6 gives 200. If you revoke it too early, the webhook stops.**

7. Revoke the old token. Replace `<old-id>` with the ID of the old token:

   ```
   acme tokens revoke <old-id>
   ```
