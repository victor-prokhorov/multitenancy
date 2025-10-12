https://opentofu.org/docs/intro/install/deb/

```sh
ssh-keygen -t ed25519
aws configure
tofu init
tofu plan
tofu apply
```

```sh
tofu output
```

```sh
# from the local machine configured with aws to get the secret
aws secretsmanager get-secret-value --secret-id $(tofu output -raw rds_password_secret_arn) --query SecretString --output text
tofu output rds_endpoint
ssh ubuntu@13.38.102.159
# now enter endpoint then secret
psql -h <RDS_ENDPOINT> -U postgres -d purchase
purchase=> \dn
      List of schemas
  Name  |       Owner
--------+-------------------
 public | pg_database_owner
(1 row)
```

```sh
tofu destroy
```
