https://opentofu.org/docs/intro/install/deb/

```sh
ssh-keygen -t ed25519
aws configure
tofu init
tofu plan
tofu apply
```

```sh
tofu refresh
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

```text
TASK [Display Jenkins initial admin password] *************************************************************************************************************************************************
ok: [13.37.226.167] => {
    "msg": "Jenkins initial admin password: 1cf82e4de7424f7998f188d7f1dabcff\n"
}

aws secretsmanager get-secret-value \
    --secret-id $(tofu output -raw jenkins_credentials_secret_arn) \
    --query SecretString \
    --output text | jq .
{
  "access_key_id": "AKIA336KHWCLNCIVC7MP",
  "region": "eu-west-3",
  "secret_access_key": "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"
}
```

```sh
tofu destroy
```

of course it wasn't great idea to store the state locally
```sh
$ rsync victorprokhorov@raspberrypi.local:~/multitenancy/infra/terraform.tfstate infra/terraform.tfstate
```

and pass private key from pi as well
```sh
ssh ubuntu@13.37.226.167 -i ~/.ssh/piprivateid
```
