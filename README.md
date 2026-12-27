# Ababuzubü

Windows için tek dosyalık, resmî olmayan Telegram masaüstü istemcisi. Rust ile yazılmıştır.
Telegram API'sini kullanır ve Telegram ekosisteminin parçasıdır, ama Telegram ile bağlantılı değildir.

**[Son sürümü indir](https://github.com/pirtik-sketch/ababuzubu/releases/latest)** (Windows 10 veya üstü, 64 bit, beta)

Lisans: [LICENSE](LICENSE) · Açık kaynak bildirimleri: [THIRD_PARTY.md](THIRD_PARTY.md)

## Derleme (GitHub Actions)

1. https://my.telegram.org adresinden kendi `api_id` ve `api_hash` değerlerini al.
2. Depoda **Settings > Secrets and variables > Actions** altına `TELEGRAM_API_ID` ve
   `TELEGRAM_API_HASH` olarak ekle.
3. **Actions > Ababuzubu Windows > Run workflow** ile başlat. Sonuç: `Ababuzubu.exe`.

## Tek exe nasıl çalışır

`Ababuzubu.exe` ilk açılışta gereken kitaplıkları
`%LOCALAPPDATA%\Ababuzubu\runtime` altına açar ve programı oradan başlatır. Güncellemek için
exe'yi yenisiyle değiştirmek yeterlidir. Kaynak: [`onefile/`](onefile).
