# Rotate the API token for the staging webhook

This procedure takes approximately 5 minutes.

1. Make a new token:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Put the new token in AWS Secrets Manager. Replace `<new-token>` with the value from step 1.
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Wait 1 to 2 minutes. The pods must start again before you continue.

4. Do a check of the webhook health:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   Make sure that the result is 200. If the result is not 200, stop. Do not do step 5.

> **CAUTION:** Do step 5 only after step 4 gives the result 200. If you revoke the old token before the check passes, the webhook stops.

5. Revoke the old token. Replace `<old-id>` with the ID of the old token.
   ```
   acme tokens revoke <old-id>
   ```
