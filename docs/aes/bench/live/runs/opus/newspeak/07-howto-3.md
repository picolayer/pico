Tokenrotate stagewebhook. Fiveminute work.

1. Make newtoken:
   ```
   acme tokens create --env staging --name webhook
   ```
2. Store newtoken:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
3. Restart pods:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods unready one to two minutes. Wait.
4. Check health:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   Must return 200. Not 200: stop. Unrevoke oldtoken.
5. Revoke oldtoken:
   ```
   acme tokens revoke <old-id>
   ```
   Only after step 4 passes. Revoke early: webhook dead.
