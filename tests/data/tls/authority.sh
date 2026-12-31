#!/bin/sh
# ==========================================================================
# KELORIN / Test certificates
#
# File     : tests/data/tls/authority.sh
# Purpose  : Create the certificates and keys of the TLS tests in a directory.
# Contract : The first argument is an existing empty directory. Keys are only
#            for one test run. OPENSSL may name the certificate tool.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
tool=${OPENSSL:-openssl}
cd "$1"

cat > config <<'TEXT'
[ req ]
distinguished_name = name
prompt = no
[ name ]
CN = Test
[ ca ]
default_ca = authority
[ authority ]
dir = .
database = index
serial = serial
new_certs_dir = .
default_md = sha256
policy = policy
unique_subject = no
email_in_dn = no
[ policy ]
commonName = supplied
[ root ]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
[ good ]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = DNS:localhost, DNS:good.test, IP:127.0.0.1
[ wrong ]
basicConstraints = critical, CA:FALSE
extendedKeyUsage = serverAuth
subjectAltName = DNS:other.test
[ wild ]
basicConstraints = critical, CA:FALSE
extendedKeyUsage = serverAuth
subjectAltName = DNS:*.wild.test
[ plain ]
basicConstraints = critical, CA:FALSE
extendedKeyUsage = serverAuth
[ purpose ]
basicConstraints = critical, CA:FALSE
extendedKeyUsage = clientAuth
subjectAltName = DNS:localhost
TEXT
: > index
printf '01\n' > serial

new_key() { "$tool" ecparam -name prime256v1 -genkey -noout -out "$1.key"; }

# Some versions of the tool ignore a subject on the command line.
call() { sed "s/^CN = .*/CN = $1/" config > named; }

# Arguments: name, extensions, common name.
own() {
    new_key "$1"
    call "$3"
    "$tool" req -new -x509 -sha256 -key "$1.key" -days 90 \
        -config named -extensions "$2" -out "$1.pem"
}

# Arguments: name, authority, extensions, common name, first and last moment.
sign() {
    if [ ! -f "$1.key" ]; then new_key "$1"; fi
    call "$4"
    "$tool" req -new -sha256 -key "$1.key" -config named -out "$1.request"
    "$tool" ca -batch -notext -config config -extensions "$3" -cert "$2.pem" \
        -keyfile "$2.key" -startdate "$5" -enddate "$6" -in "$1.request" -out "$1.pem"
}

moment() { python3 -c 'import datetime, sys
now = datetime.datetime.now(datetime.timezone.utc)
print((now + datetime.timedelta(days=int(sys.argv[1]))).strftime("%Y%m%d%H%M%SZ"))' "$1"; }
before=$(moment -2)
after=$(moment 90)

own root root 'Test Authority'
own stranger root 'Unknown Authority'
own self good localhost
sign inter root root 'Test Intermediate' "$before" "$after"
sign good root good good "$before" "$after"
sign wrong root wrong wrong "$before" "$after"
sign wild root wild wild "$before" "$after"
sign plain root plain localhost "$before" "$after"
sign purpose root purpose purpose "$before" "$after"
sign expired root good expired "$(moment -60)" "$(moment -10)"
sign future root good future "$(moment 10)" "$(moment 60)"
sign deep inter good deep "$before" "$after"
sign unknown stranger good unknown "$before" "$after"
"$tool" genrsa -out weak.key 1024
sign weak root good weak "$before" "$after"
"$tool" ec -in good.key -aes128 -passout pass:secret -out locked.key
sed 3d good.pem > damaged.pem
