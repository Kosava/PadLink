# DKMS needs headers for the kernel in use, even when a different kernel
# already provides Arch's virtual LINUX-HEADERS dependency.
kernel=$(cat "/usr/lib/modules/$(uname -r)/pkgbase") || {
    echo "Nedostaje pkgbase za aktivni kernel. Proveri da li treba restart posle ažuriranja." >&2
    exit 1
}
case "$kernel" in
    *[!a-zA-Z0-9-]*|'') echo "Nepoznat paket kernela: $kernel" >&2; exit 1 ;;
esac
headers="${kernel}-headers"
driver=xone-dkms
firmware=xone-dongle-firmware
