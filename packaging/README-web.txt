عرض Rune على الويب - شاشة تسجيل دخول
=====================================

المحتوى: تطبيق Rune مبني لـ WebAssembly، شغال جوه المتصفح.

طريقة التشغيل (خطوة واحدة):
1. فك ضغط الزيب في أي مجلد.
2. دوس دبل كليك على الملف:  Open the demo.bat
   هيفتح سيرفر محلي صغير بالمتصفح على العنوان: http://localhost:8765/
   سيب نافذة الأوامر السوداء مفتوحة وانت بتجرب، ولما تخلص اقفلها.

لو الويندوز منعك من تشغيل الـ bat:
- كليك يمين على "Open the demo.bat" واختار "Run" أو افتح PowerShell في المجلد واكتب:
    powershell -NoProfile -ExecutionPolicy Bypass -File .\serve.ps1

لو عندك بايثون مثبت، بديل:
    cd <مجلد المشروع>
    python -m http.server 8765
  وبعدين افتح http://localhost:8765/

مهم: متفتحش ملف index.html بالدبل كليك مباشرة. ملفات WASM مش بتشتغل من file://
لازم سيرفر محلي، عشان كده فيه الـ bat.

بيانات الدخول:
    Username: ahmed
    Password: ahmed
لو غلط هيطلع رسالة خطأ حمراء بصوت عالي (alert assertive) + فوكس يرجع لخانة اليوزرنيم.
لو صح هيطلع "Welcome back, Ahmed" + رسالة إعلان.

اللي المفروض NVDA يقوله في المتصفح:
- عنوان الصفحة، ثم heading level 1 اسمه "Rune Login Demo"
- form اسمه "Sign in" فيه edit اسمه "Username" و edit اسمه "Password" (الباسورد مخفي، NVDA مش هيقرا القيمة)
- زرار "Sign in" وزرار "Reset"
- navigation > list > 3 links: Home / Settings / Help
- status line (live polite) بيعلن آخر حاجة حصلت
