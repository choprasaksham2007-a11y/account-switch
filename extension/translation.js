// Spanish and Hindi additions to the original English, Italian and Chinese catalog.
// Each row has a stable key. The standalone preview and extension share this data.
export const moreLanguages = Object.fromEntries((
`
switched|Cuenta cambiada|खाता बदल गया
privateSetup|Versión privada. Abre el instalador incluido o ejecuta Start download preview.cmd antes de conectar.|निजी संस्करण। दिया गया सेटअप खोलें या कनेक्ट करने से पहले Start download preview.cmd चलाएँ।
localHint|Comprueba la descarga con el SHA-256 de START HERE.txt antes de abrirla. Usa el instalador incluido si no funciona la vista previa.|खोलने से पहले START HERE.txt में SHA-256 से मिलाएँ। प्रीव्यू बंद हो तो साथ आया सेटअप खोलें।
permission|Permite las notificaciones de Chrome para recibir avisos de uso.|सीमा की सूचना के लिए Chrome में नोटिफ़िकेशन चालू करें।
back|Volver|वापस
cancel|Cancelar|रद्द करें
save|Guardar|सहेजें
close|Cerrar|बंद करें
settings|Ajustes|सेटिंग्स
refresh|Actualizar uso|उपयोग अपडेट करें
connected|Conectado|कनेक्ट हुआ
retry|Comprobar conexión|कनेक्शन जाँचें
title|Todas tus cuentas a un clic.|अपने सभी खाते एक जगह।
intro|Gestiona tus cuentas de Codex y Antigravity desde Chrome. Los datos de acceso se quedan en este equipo.|Chrome में Codex और Antigravity खाते सँभालें। साइन-इन की जानकारी इसी कंप्यूटर पर रहती है।
setup|Conectar descarga un instalador para Windows. Ábrelo una vez para vincular Chrome con el conector local.|कनेक्ट करने पर Windows सेटअप डाउनलोड होगा। Chrome को लोकल कनेक्टर से जोड़ने के लिए इसे एक बार खोलें।
connect|Conectar Codex|Codex से जोड़ें
demo|Demo|डेमो
tryDemo|Probar demo|डेमो आज़माएँ
exitDemo|Salir de la demo|डेमो से बाहर
fake|Solo demo. Los cambios en los perfiles de ejemplo duran hasta que salgas.|सिर्फ़ डेमो। बाहर निकलने तक बदलाव नमूना खातों पर रहेंगे।
setupTitle|Finalizar conexión|कनेक्शन पूरा करें
setupHint|Abre el instalador desde las descargas de Chrome. Vuelve y comprueba la conexión al terminar.|Chrome के डाउनलोड से सेटअप खोलें। पूरा होने पर यहाँ कनेक्शन जाँचें।
redownload|Volver a descargar|दोबारा डाउनलोड करें
offline|Abre la extensión de Chrome instalada para conectar.|कनेक्ट करने के लिए इंस्टॉल किया हुआ Chrome एक्सटेंशन खोलें।
welcome|Añade tu primera cuenta|पहला खाता जोड़ें
welcomeHint|Guarda la sesión actual o inicia sesión en otra cuenta.|मौजूदा साइन-इन सहेजें या दूसरे खाते में साइन इन करें।
add|Añadir cuenta|खाता जोड़ें
addDemo|Añadir ejemplo|नमूना जोड़ें
provider|Servicio|सेवा
register|Guardar sesión actual|मौजूदा साइन-इन सहेजें
signIn|Iniciar sesión en el navegador|ब्राउज़र में साइन इन
signInHint|Abre la página oficial y guarda otra sesión sin cambiar de cuenta.|बिना खाता बदले आधिकारिक पेज पर साइन इन करें और दूसरा खाता सहेजें।
registerHint|Guarda en este equipo una copia de la sesión que ya usas.|अभी जिस खाते का उपयोग कर रहे हैं उसकी लॉगिन कॉपी यहाँ रखें।
consent|Account Switcher guarda la sesión en este equipo para cambiar de cuenta. Guarda solo las cuentas que tienes permiso para usar.|Account Switcher इस कंप्यूटर पर साइन-इन सहेजता है। सिर्फ़ वही खाते सहेजें जिन्हें इस्तेमाल करने की अनुमति है।
pending|Termina de iniciar sesión|साइन इन पूरा करें
pendingHint|Completa el proceso en el navegador o cancélalo aquí.|ब्राउज़र में साइन इन करें या यहाँ रद्द करें।
addAnother|Añadir otra cuenta|दूसरा खाता जोड़ें
previous|Volver a la anterior|पिछला खाता
accounts|Cuentas|खाते
account|Detalles de la cuenta|खाते की जानकारी
active|Activa|सक्रिय
manage|Gestionar|प्रबंधन
manageTitle|Gestionar cuentas|खाते सँभालें
manageHint|Arrastra para reordenar por servicio. Selecciona un perfil para editarlo.|एक सेवा के भीतर क्रम बदलने के लिए खींचें। बदलाव के लिए प्रोफ़ाइल चुनें।
drag|Arrastrar para reordenar|क्रम बदलने के लिए खींचें
up|Subir|ऊपर
down|Bajar|नीचे
pin|Fijar cuenta|खाता पिन करें
unpin|Desfijar cuenta|पिन हटाएँ
note|Nota de la cuenta|खाते का नोट
noteHint|Nombre opcional, por ejemplo Trabajo|वैकल्पिक नाम, जैसे काम
search|Buscar cuentas|खाते खोजें
noMatch|No se encontraron cuentas|कोई खाता नहीं मिला
clearSearch|Borrar búsqueda|खोज साफ़ करें
remaining|Restante|शेष
remaining5|Quedan 5 h|5 घं. शेष
remaining7|Quedan 7 d|7 दिन शेष
remaining30|Quedan 30 d|30 दिन शेष
verifyLive|Verificar el uso real después del cambio|बदलने के बाद ताज़ा उपयोग जाँचें
usageVerified|Codex confirmó la nueva sesión y devolvió datos actuales.|Codex ने नया लॉगिन और ताज़ा उपयोग सत्यापित किया।
usageUnverified|La sesión cambió. No se pudo verificar el uso. Revisa los detalles de la cuenta.|खाता बदला गया। ताज़ा उपयोग सत्यापित नहीं हुआ। खाते की जानकारी देखें।
verifySaveFailed|No se pudo guardar la verificación.|सत्यापन का नतीजा नहीं सहेजा जा सका।
available|Disponible|उपलब्ध
resets|Reinicio|रीसेट
credits|Créditos|क्रेडिट
resetCount|Reinicios|रीसेट शेष
plan|Plan|प्लान
valid|Válida hasta|मान्यता
asOfLogin|Información del último inicio de sesión. Consulta los datos de facturación con el proveedor.|यह जानकारी पिछले साइन-इन की है। बिल की जानकारी सेवा प्रदाता से जाँचें।
updated|Última comprobación|पिछली जाँच
unavailable|Uso no disponible|उपयोग उपलब्ध नहीं
stale|Actualizar|अपडेट करें
remove|Eliminar cuenta|खाता हटाएँ
removeHint|¿Eliminar el perfil guardado en este equipo? La cuenta en línea seguirá activa.|इस कंप्यूटर से सहेजी गई प्रोफ़ाइल हटाएँ? ऑनलाइन खाता चालू रहेगा।
confirmRemove|Eliminar perfil|प्रोफ़ाइल हटाएँ
switchTo|¿Cambiar a esta cuenta?|इस खाते पर जाएँ?
switchAct|Cambiar cuenta|खाता बदलें
restart|Codex puede cerrarse y abrirse de nuevo. Termina las tareas y guarda el trabajo antes de cambiar. Las nuevas sesiones de CLI usarán la cuenta seleccionada.|Codex बंद होकर दोबारा खुल सकता है। पहले काम पूरा करके सहेजें। नए CLI सत्र चुना हुआ खाता इस्तेमाल करेंगे।
force|Permitir cierre forzado si hace falta|ज़रूरत पर बलपूर्वक बंद करने दें
forceWarn|Forzar el cierre de Codex interrumpe las tareas y puede causar pérdida de cambios.|बलपूर्वक बंद करने से टास्क रुकेंगे और बिना सहेजा काम खो सकता है।
agSwitch|Actualiza la sesión local de Antigravity para nuevas sesiones de CLI. Codex seguirá abierto.|आगे के CLI सत्रों के लिए Antigravity का लॉगिन बदलें। Codex खुला रहेगा।
theme|Apariencia|थीम
display|Pantalla|डिस्प्ले
language|Idioma|भाषा
light|Clara|लाइट
dark|Oscura|डार्क
system|Sistema|सिस्टम
rows|Cuentas por página|हर पेज पर खाते
previousPage|Página anterior|पिछला पेज
nextPage|Página siguiente|अगला पेज
checked|Suscripción comprobada|सदस्यता जाँची गई
showFive|Mostrar uso de 5 horas|5 घंटे का उपयोग दिखाएँ
badge|Mostrar porcentaje en el icono|आइकन पर प्रतिशत
window|Periodo del icono y alertas|बैज और अलर्ट अवधि
five|5 horas|5 घंटे
weekly|7 días|7 दिन
fallback|Si falta el periodo elegido se usa uno disponible, incluidos los planes de 30 días.|चुनी अवधि न मिले तो 30 दिन समेत दूसरी उपलब्ध अवधि दिखती है।
monitor|Actualizar en segundo plano|बैकग्राउंड अपडेट
monitorConsent|La actualización automática está activa por defecto. Consulta el uso de cada cuenta guardada con su proveedor. Puedes desactivarla en Ajustes.|डिफ़ॉल्ट रूप से बैकग्राउंड में सभी सहेजे खातों का उपयोग जाँचा जाता है। इसे सेटिंग्स में बंद कर सकते हैं।
monitorHint|Deja Chrome abierto y el equipo activo para las comprobaciones automáticas.|अपने आप जाँच के लिए Chrome खुला और कंप्यूटर चालू रखें।
low|Aviso de cuota baja|कम कोटे का अलर्ट
off|No|बंद
automation|Automatización|ऑटोमेशन
autoReset|Usar reinicios por caducar|समाप्त हो रहे रीसेट इस्तेमाल करें
spend|¿Permitir el gasto automático?|अपने आप क्रेडिट खर्च करने दें?
spendHint|Al cumplir los requisitos se gastarán créditos de reinicio próximos a caducar en las cuentas de Codex guardadas. No se pueden recuperar.|उपलब्ध सहेजे गए Codex खातों पर योग्य रीसेट क्रेडिट समाप्ति से पहले अपने आप खर्च होंगे। ये वापस नहीं मिलते।
spendIntro|Gasta automáticamente créditos de reinicio de Codex antes de que caduquen.|समाप्त होने से पहले सहेजे गए रीसेट क्रेडिट अपने आप खर्च होंगे।
enable|Permitir uso automático|अपने आप इस्तेमाल करने दें
log|Actividad|गतिविधि
emptyLog|Sin actividad|कोई गतिविधि नहीं
version|Extensión|एक्सटेंशन
connector|Conector local|लोकल कनेक्टर
updates|Buscar actualizaciones automáticamente|अपडेट अपने आप जाँचें
update|Buscar actualizaciones|अपडेट जाँचें
updateAvailable|Actualizar el conector|कनेक्टर अपडेट करें
updateNote|Chrome actualiza la extensión. Ejecuta el instalador para actualizar el conector.|Chrome एक्सटेंशन अपडेट करता है। कनेक्टर अपडेट करने के लिए सेटअप चलाएँ।
failed|Algo salió mal. Vuelve a intentarlo.|कुछ गड़बड़ हुई। दोबारा कोशिश करें।
retryStatus|Volver a cargar|फिर लोड करें
loading|En curso…|जारी है…
switching|Cambiando cuenta…|खाता बदल रहा है…
notice|Revisar reinicios|रीसेट विवरण देखें
local|Perfiles locales|लोकल प्रोफ़ाइल
limit|0 desactiva los avisos. El umbral va del 1 al 99%.|0 से बंद, 1–99% से अलर्ट।
actionOnly|Solo vista previa|सिर्फ़ प्रीव्यू
`).trim().split('\n').map(line=>{const [key,...values]=line.split('|');return [key,values];}));
export const appLabels = Object.fromEntries((
`
review|Check profile|Controlla profilo|检查账号|Revisar perfil|प्रोफ़ाइल जाँचें
reviewLoginAction|Review Codex login|Verifica accesso a Codex|核对 Codex 登录|Revisar sesión de Codex|Codex लॉगिन जाँचें
subscription|Subscription|Abbonamento|订阅|Suscripción|सदस्यता
accountState|Status|Stato|状态|Estado|स्थिति
renewal|Renewal|Rinnovo|续订|Renovación|नवीनीकरण
paymentPastDue|Payment overdue|Pagamento scaduto|付款逾期|Pago vencido|भुगतान बकाया
billingActive|Active|Attivo|有效|Activa|सक्रिय
billingInactive|Inactive|Inattivo|未生效|Inactiva|निष्क्रिय
notReported|Unknown|Non disponibile|未知|Sin datos|जानकारी नहीं
billingDue|Payment overdue|Pagamento scaduto|付款逾期|Pago vencido|भुगतान बकाया
renews|Renews|Rinnovo|续订于|Se renueva el|नवीनीकरण
ends|Ends|Scadenza|到期于|Finaliza el|समाप्ति
autoRenewOn|Automatic|Automatico|自动续订|Automática|स्वचालित
autoRenewOff|Off|Disattivato|关闭|Desactivada|बंद
billingFresh|Live|In tempo reale|实时|En directo|लाइव
billingCached|Cached|Salvato|已缓存|Guardado|सहेजी जानकारी
loginSnapshot|At sign-in|All’accesso|登录时|Al iniciar sesión|साइन इन के समय
billingCooldown|A check just ran. Wait before checking again.|Controllo appena eseguito. Attendi prima di riprovare.|刚刚已检查，请稍后再试。|Se acaba de realizar una consulta. Espera antes de repetirla.|अभी जाँच हुई है। फिर जाँचने से पहले थोड़ा इंतज़ार करें।
billingMissing|Billing unavailable|Dati non disponibili|账单不可用|Facturación no disponible|बिलिंग उपलब्ध नहीं
keepReaders|Faster repeat refreshes|Aggiornamenti ripetuti più rapidi|加快重复刷新|Actualizaciones repetidas más rápidas|दोबारा तेज़ी से रीफ़्रेश करें
readerLocal|Only the installed Codex CLI checks usage. Up to five readers stay ready for 60 seconds.|Solo la CLI di Codex installata verifica le quote. Fino a cinque processi restano attivi per 60 secondi.|仅使用已安装的 Codex CLI 查询用量。最多五个进程保留 60 秒。|Solo la CLI de Codex instalada consulta el uso. Hasta cinco procesos siguen activos durante 60 segundos.|सिर्फ़ इंस्टॉल किया गया Codex CLI उपयोग की जाँच करता है। अधिकतम पाँच प्रोसेस 60 सेकंड तक तैयार रहते हैं।
readerUpgrade|Speed up the first refresh|Velocizza il primo aggiornamento|加快首次刷新|Acelerar la primera actualización|पहला रीफ़्रेश तेज़ करें
readerHint|Each click requests fresh usage directly from ChatGPT when available. Codex can keep up to five fallback readers ready for 60 seconds.|Ogni clic richiede dati aggiornati direttamente a ChatGPT quando possibile. Codex può tenere pronti fino a cinque processi di riserva per 60 secondi.|每次点击都会尽可能直接从 ChatGPT 获取最新用量。Codex 可将最多五个备用进程保留 60 秒。|Cada clic consulta el uso actual directamente en ChatGPT cuando es posible. Codex puede mantener hasta cinco procesos de respaldo durante 60 segundos.|हर क्लिक पर उपलब्ध होने पर ChatGPT से सीधे नया उपयोग डेटा लिया जाता है। Codex ज़रूरत पड़ने पर पाँच प्रक्रियाएँ 60 सेकंड तक तैयार रख सकता है।
readerConsent|For manual checks, the local app can send your existing Codex access token and workspace ID to the usage service at chatgpt.com. Up to five local Codex processes can keep sign-ins in memory for 60 seconds. The app removes temporary login files for encrypted profiles before waiting. Turn this off to close the extra processes.|Per le verifiche manuali, l’app locale può inviare il token di accesso Codex e l’identificativo dell’area di lavoro a chatgpt.com. Fino a cinque processi Codex locali possono tenere gli accessi in memoria per 60 secondi. Prima dell’attesa, l’app elimina i file di accesso temporanei dei profili cifrati. Disattiva per chiudere i processi aggiuntivi.|手动刷新时，本地应用可将现有 Codex 访问令牌和工作区 ID 发送到 chatgpt.com 的用量服务。 最多五个本地 Codex 进程可在内存中保留登录状态 60 秒。等待期间，加密档案的临时登录文件会被删除。关闭此选项即可结束额外进程。|Para consultas manuales, la aplicación local puede enviar el token de acceso de Codex y el ID del espacio de trabajo al servicio de uso de chatgpt.com. Hasta cinco procesos locales de Codex pueden mantener sesiones en memoria durante 60 segundos. La aplicación borra los archivos temporales de acceso de perfiles cifrados antes de esperar. Desactiva la opción para cerrar los procesos adicionales.|मैन्युअल जाँच में स्थानीय ऐप आपका मौजूदा Codex ऐक्सेस टोकन और कार्यस्थान आईडी chatgpt.com की उपयोग सेवा को भेज सकता है। पाँच स्थानीय Codex प्रक्रियाएँ 60 सेकंड तक लॉगिन को मेमोरी में रख सकती हैं। इंतज़ार से पहले ऐप एन्क्रिप्टेड प्रोफ़ाइल की अस्थायी लॉगिन फ़ाइलें हटा देता है। अतिरिक्त प्रक्रियाएँ बंद करने के लिए यह विकल्प बंद करें।
readerPause|Unavailable while PIN protection, automatic resets or live subscription checks are on.|Non disponibile con PIN, ripristini automatici o verifiche degli abbonamenti in tempo reale.|开启 PIN 保护、自动重置或实时订阅查询时不可用。|No disponible con protección por PIN, reinicios automáticos o consultas de suscripción en tiempo real.|पिन सुरक्षा, ऑटोमैटिक रीसेट या लाइव सदस्यता जाँच के दौरान उपलब्ध नहीं है।
liveBilling|Check live subscription details|Controlla gli abbonamenti online|联网检查订阅详情|Consultar suscripciones en línea|सदस्यता की ताज़ा जानकारी जाँचें
billingConsent|Usage refreshes also ask ChatGPT for each saved Codex account’s plan, renewal and payment status. The app sends that account’s ID and login token to chatgpt.com and saves the result locally.|L’aggiornamento delle quote verifica anche piano, rinnovo e pagamenti per ogni account Codex salvato. L’app invia ID e token di accesso a chatgpt.com e salva il risultato in locale.|刷新用量时，还会向 ChatGPT 查询每个已保存 Codex 账号的套餐、续订和付款状态。应用会将该账号的 ID 和登录令牌发送至 chatgpt.com，并在本机保存结果。|Al actualizar las cuotas, también se consultan el plan, la renovación y los pagos de cada cuenta de Codex guardada. La app envía su ID y token de acceso a chatgpt.com y guarda el resultado localmente.|उपयोग अपडेट करते समय हर सहेजे गए Codex खाते का प्लान, नवीनीकरण और भुगतान स्थिति भी जाँची जाएगी। ऐप उस खाते की आईडी और लॉगिन टोकन chatgpt.com को भेजता है और नतीजा इस डिवाइस पर सहेजता है।
billingOptIn|Turn on live subscription checks in Settings to see renewal and payment status.|Attiva il controllo online in Impostazioni per vedere rinnovo e pagamenti.|在设置中开启联网检查订阅详情，即可查看续订和付款状态。|Activa las consultas en línea en Ajustes para ver la renovación y los pagos.|नवीनीकरण और भुगतान स्थिति देखने के लिए सेटिंग्स में सदस्यता की जाँच चालू करें।
refreshBilling|Check subscription|Controlla abbonamento|检查订阅|Consultar suscripción|सदस्यता जाँचें
billingSignIn|Sign in to this account again to check its subscription.|Accedi di nuovo per controllare l’abbonamento.|请重新登录此账号以检查订阅。|Vuelve a iniciar sesión para consultar la suscripción.|सदस्यता जाँचने के लिए इस खाते में दोबारा साइन इन करें।
billingDenied|ChatGPT didn’t allow this subscription check.|ChatGPT non ha consentito la verifica.|ChatGPT 未允许检查此订阅。|ChatGPT no permitió esta consulta.|ChatGPT ने इस सदस्यता की जाँच की अनुमति नहीं दी।
billingLimited|Too many subscription checks. Try again later.|Troppi controlli. Riprova più tardi.|检查次数过多。请稍后重试。|Demasiadas consultas. Inténtalo más tarde.|बहुत बार जाँच की गई। बाद में फिर कोशिश करें।
billingInvalid|ChatGPT returned incomplete subscription details.|ChatGPT ha fornito dati incompleti sull’abbonamento.|ChatGPT 返回的订阅详情不完整。|ChatGPT devolvió datos incompletos de la suscripción.|ChatGPT से सदस्यता की अधूरी जानकारी मिली।
billingFailed|Couldn’t update the subscription. Try again later.|Impossibile aggiornare l’abbonamento. Riprova più tardi.|无法更新订阅信息。请稍后重试。|No se pudo actualizar la suscripción. Inténtalo más tarde.|सदस्यता अपडेट नहीं हुई। बाद में फिर कोशिश करें।
identityDrift|The active Codex login differs from the saved profile. Check the account and workspace in Codex before saving it.|L’accesso attivo è diverso dal profilo salvato. Verifica account e area di lavoro in Codex prima di salvare.|当前 Codex 登录与保存的账号不一致。请先在 Codex 核对账号和工作区，再保存登录。|La sesión activa no coincide con el perfil guardado. Comprueba la cuenta y el espacio de trabajo de Codex antes de guardarla.|सक्रिय Codex लॉगिन सहेजी प्रोफ़ाइल से अलग है। सहेजने से पहले Codex में खाता और कार्यक्षेत्र जाँचें।
reviewLogin|Save the login currently open in Codex? This updates its matching profile or adds a new one.|Salvare l’accesso attuale di Codex? Il profilo corrispondente verrà aggiornato o ne verrà creato uno nuovo.|保存 Codex 当前的登录？这会更新匹配的账号或添加新账号。|¿Guardar la sesión abierta en Codex? Se actualizará el perfil correspondiente o se añadirá uno nuevo.|Codex में मौजूदा लॉगिन सहेजें? मिलती प्रोफ़ाइल अपडेट होगी या नई जोड़ी जाएगी।
quitFirst|Codex is still running. Save your work, quit Codex completely, then retry the switch. Your login hasn’t changed.|Codex è ancora in esecuzione. Salva il lavoro, esci da Codex e riprova. L’accesso non è cambiato.|Codex 仍在运行。保存工作，完全退出 Codex 后重试。登录未改变。|Codex sigue en ejecución. Guarda tu trabajo, cierra Codex por completo y vuelve a intentarlo. Tu sesión no ha cambiado.|Codex अभी भी चल रहा है। काम सहेजें, Codex पूरी तरह बंद करें और फिर खाता बदलें। आपका लॉगिन नहीं बदला है।
startIndependently|Open Account Switcher directly from File Explorer so it can restart Codex safely.|Apri Account Switcher da Esplora file per riavviare Codex in sicurezza.|请从文件资源管理器直接启动 Account Switcher，确保可以安全重启 Codex。|Abre Account Switcher desde el Explorador de archivos para reiniciar Codex de forma segura.|Codex को सुरक्षित रूप से फिर शुरू करने के लिए फ़ाइल एक्सप्लोरर से Account Switcher खोलें।
sortHint|Use the arrows or Alt + ↑ / ↓ on a profile. Pinned profiles follow the active account.|Usa le frecce o Alt + ↑ / ↓ su un profilo. I preferiti seguono l’account attivo.|选中账号后可用箭头或 Alt + ↑ / ↓ 排序。已固定账号排在当前账号之后。|Usa las flechas o Alt + ↑ / ↓ en un perfil. Los perfiles fijados van después del activo.|प्रोफ़ाइल पर तीर या Alt + ↑ / ↓ दबाएँ। पिन की गई प्रोफ़ाइल सक्रिय खाते के बाद दिखती हैं।
startup|Open at login|Apri all’accesso|登录时启动|Abrir al iniciar sesión|लॉगिन पर खोलें
startupEnable|Open Account Switcher whenever you sign in to this computer?|Aprire Account Switcher quando accedi al computer?|每次登录这台电脑时打开 Account Switcher？|¿Abrir Account Switcher cuando inicies sesión en este equipo?|इस कंप्यूटर पर साइन इन करते ही Account Switcher खोलें?
startupDisable|Stop opening Account Switcher when you sign in to this computer?|Non aprire più Account Switcher quando accedi al computer?|登录这台电脑时不再打开 Account Switcher？|¿Dejar de abrir Account Switcher cuando inicies sesión?|इस कंप्यूटर पर साइन इन करते ही Account Switcher खुलना बंद करें?
startupFailed|Couldn’t update startup. Check your computer’s login items.|Impossibile aggiornare l’avvio. Controlla gli elementi di login.|无法更改启动设置。请检查电脑的登录项。|No se pudo cambiar el inicio. Revisa los elementos de inicio de sesión.|स्टार्टअप अपडेट नहीं हुआ। कंप्यूटर की लॉगिन सेटिंग्स जाँचें।
highlightPointer|Highlight my pointer after a switch|Evidenzia il puntatore dopo il cambio|切换后高亮鼠标指针|Resaltar el puntero tras cambiar|खाता बदलने पर माउस पॉइंटर दिखाएँ
hideOnClose|Keep running in the tray when closed|Resta attivo nell’area di notifica alla chiusura|关闭窗口后在托盘中运行|Mantener en la bandeja al cerrar|विंडो बंद करने पर ट्रे में चालू रखें
trayPercent|Show percentage in the tray|Mostra percentuale nell’area di notifica|在托盘中显示百分比|Mostrar porcentaje en la bandeja|ट्रे में प्रतिशत दिखाएँ
menuBar|Menu bar|Barra dei menu|菜单栏|Barra de menús|मेन्यू बार
menuPercent|Show percentage in the menu bar|Mostra percentuale nella barra dei menu|在菜单栏显示百分比|Mostrar porcentaje en la barra de menús|मेन्यू बार में प्रतिशत दिखाएँ
enableTray|Turn on the tray icon and background refresh for reminders.|Attiva l’icona e l’aggiornamento in background per i promemoria.|启用托盘图标和后台刷新以接收提醒。|Activa el icono de bandeja y la actualización en segundo plano para recibir avisos.|रिमाइंडर के लिए ट्रे आइकन और बैकग्राउंड रिफ्रेश चालू करें।
monitorForAlerts|Turn on background refresh for reminders.|Attiva l’aggiornamento in background per i promemoria.|开启后台刷新以接收提醒。|Activa la actualización en segundo plano para recibir avisos.|रिमाइंडर के लिए बैकग्राउंड रिफ्रेश चालू करें।
checkReleases|Check GitHub hourly|Controlla GitHub ogni ora|每小时检查 GitHub|Consultar GitHub cada hora|हर घंटे GitHub पर जाँचें
checkConsent|Checks GitHub for new versions while Account Switcher is running. You choose when to download and install.|Controlla le novità su GitHub mentre l’app è aperta. Scegli tu quando scaricare e installare.|Account Switcher 运行时会在 GitHub 检查新版本。由你决定何时下载和安装。|Busca nuevas versiones en GitHub mientras Account Switcher está abierto. Tú decides cuándo descargar e instalar.|Account Switcher चालू रहने पर GitHub पर नए संस्करण की जाँच होती है। डाउनलोड और इंस्टॉल का समय आप चुनते हैं।
releaseFailed|Couldn’t reach the GitHub release. Try again later.|Versione GitHub non raggiungibile. Riprova più tardi.|无法访问 GitHub 发行版。请稍后重试。|No se pudo acceder a la versión de GitHub. Inténtalo más tarde.|GitHub रिलीज़ नहीं खुली। बाद में फिर कोशिश करें।
latestRelease|Latest release|Ultima versione|最新版本|Última versión|नवीनतम संस्करण
openRelease|Open release on GitHub|Apri versione su GitHub|在 GitHub 查看版本|Ver versión en GitHub|GitHub पर रिलीज़ खोलें
desktopMac|Account Switcher for Mac|Account Switcher per Mac|Mac 版 Account Switcher|Account Switcher para Mac|Mac के लिए Account Switcher
macSetup|Open Codex and Antigravity Account Switcher Setup.app in the downloaded Mac package. After setup, return here and check the connection.|Apri Codex and Antigravity Account Switcher Setup.app nel pacchetto per Mac scaricato. Al termine torna qui e verifica la connessione.|打开已下载的 Mac 安装包内的 Codex and Antigravity Account Switcher Setup.app。安装完成后，返回此处检查连接。|Abre Codex and Antigravity Account Switcher Setup.app en el paquete de Mac descargado. Una vez instalado, vuelve aquí y comprueba la conexión.|डाउनलोड किए गए Mac पैकेज में Codex and Antigravity Account Switcher Setup.app खोलें। सेटअप पूरा होने पर यहाँ आकर कनेक्शन जाँचें।
macPicture|This picture appears on the active account in Account Switcher. The Codex image overlay is available on Windows.|L’immagine appare sull’account attivo in Account Switcher. La sovrapposizione su Codex è disponibile su Windows.|该图片会显示在 Account Switcher 的当前账号上。Codex 图片叠加层可在 Windows 上使用。|Esta imagen aparece en la cuenta activa de Account Switcher. La superposición sobre Codex está disponible en Windows.|यह तस्वीर Account Switcher में सक्रिय खाते पर दिखेगी। Codex पर तस्वीर दिखाने की सुविधा Windows पर उपलब्ध है।
keychainHelp|Protects saved copies using your Mac’s Keychain. Your active Codex login stays in its own location. Encrypt before setting a PIN.|Protegge le copie salvate con il Portachiavi del Mac. L’accesso attivo resta nella sua cartella. Cifra le copie prima di impostare un PIN.|使用 Mac 钥匙串保护已保存的副本。当前 Codex 登录保留原处。请先加密再设置 PIN。|Protege las copias con el llavero del Mac. La sesión activa de Codex sigue en su carpeta. Cifra antes de configurar un PIN.|सहेजी कॉपियों की सुरक्षा के लिए Mac की Keychain का उपयोग होता है। मौजूदा Codex लॉगिन अपनी जगह रहेगा। पिन बनाने से पहले एन्क्रिप्ट करें।
removePinMac|Removing your PIN also disables automatic locking.|Rimuovere il PIN disattiva anche il blocco automatico.|移除 PIN 也会关闭自动锁定。|Eliminar tu PIN también desactiva el bloqueo automático.|पिन हटाने से ऑटो लॉक भी बंद हो जाता है।
desktopApp|Account Switcher for Windows|Account Switcher per Windows|Windows 版 Account Switcher|Account Switcher para Windows|Windows के लिए Account Switcher
desktopVersion|App version|Versione app|应用版本|Versión de la aplicación|ऐप का संस्करण
desktopCheck|System check|Verifica sistema|系统检查|Comprobar sistema|सिस्टम जाँच
selectReport|Select report text|Seleziona il testo del report|选中报告文本|Seleccionar texto del informe|रिपोर्ट का टेक्स्ट चुनें
desktopError|Can’t open local profiles|Impossibile aprire i profili locali|无法打开本机账号|No se pueden abrir los perfiles locales|लोकल प्रोफ़ाइल नहीं खुली
desktopRetry|Try again or explore the demo with sample accounts.|Riprova o esplora la demo con gli account di esempio.|请重试，或使用示例账号体验演示。|Inténtalo de nuevo o explora la demo con cuentas de ejemplo.|फिर से कोशिश करें या नमूना खातों के साथ डेमो आज़माएँ।
desktopIntro|Save the Codex or Antigravity login you already use, or sign in to another account. Your saved logins stay on this PC.|Salva l’accesso a Codex o Antigravity che usi già oppure accedi con un altro account. Gli accessi salvati restano su questo PC.|保存当前使用的 Codex 或 Antigravity 登录信息，也可以登录其他账号。已保存的登录信息会留在这台电脑上。|Guarda tu sesión actual de Codex o Antigravity o inicia sesión con otra cuenta. Las sesiones guardadas quedan en este equipo.|अपना मौजूदा Codex या Antigravity लॉगिन सहेजें या किसी दूसरे खाते में साइन इन करें। आपके सहेजे गए लॉगिन इसी कंप्यूटर पर रहते हैं।
desktopSwitchHint|These preferences apply when you confirm a switch. Keep this window visible during the countdown.|Queste preferenze si applicano quando confermi un cambio. Tieni la finestra visibile durante il conto alla rovescia.|这些偏好在确认切换时生效。倒计时期间请让此窗口保持可见。|Estas preferencias se aplican al confirmar un cambio. Mantén esta ventana visible durante la cuenta atrás.|ये सेटिंग बदलाव की पुष्टि करने पर लागू होती हैं। उलटी गिनती के दौरान यह विंडो खुली रखें।
savePreferenceError|Couldn’t save this preference on your PC.|Impossibile salvare la preferenza su questo PC.|无法在此电脑上保存偏好设置。|No se pudo guardar esta preferencia en el equipo.|इस कंप्यूटर पर यह सेटिंग नहीं सहेजी जा सकी।
desktopQuickWarn|A single click can restart Codex immediately and interrupt work. Forced exit stays off.|Un clic può riavviare subito Codex e interrompere il lavoro. La chiusura forzata resta disattivata.|单击切换可能会立即重启 Codex 并中断工作。不会强制退出。|Un clic puede reiniciar Codex al instante e interrumpir tu trabajo. El cierre forzado sigue desactivado.|एक क्लिक में Codex तुरंत फिर से शुरू हो सकता है और आपका काम रुक सकता है। ऐप को ज़बरदस्ती बंद नहीं किया जाएगा।
desktopAutoWarn|If a background check finds no quota left, Account Switcher may switch accounts and restart Codex. Tasks can stop. Forced exit stays off.|Se un controllo in background rileva la quota esaurita, Account Switcher può cambiare account e riavviare Codex. Il lavoro può interrompersi. La chiusura forzata resta disattivata.|如果后台检查发现额度用完，Account Switcher 可能会切换账号并重启 Codex。任务可能会中断。不会强制退出。|Si una comprobación detecta que se agotó la cuota, Account Switcher puede cambiar de cuenta y reiniciar Codex. Las tareas pueden detenerse. El cierre forzado sigue desactivado.|बैकग्राउंड जाँच में कोटा खत्म मिलने पर Account Switcher खाता बदल सकता है और Codex फिर से शुरू कर सकता है। काम रुक सकता है। ऐप को ज़बरदस्ती बंद नहीं किया जाएगा।
desktopMonitor|While Account Switcher is open, check usage with each saved account’s provider. Keep the computer awake for automatic checks.|Con Account Switcher aperto, verifica le quote con il fornitore di ogni account salvato. Mantieni il PC attivo per i controlli automatici.|Account Switcher 打开时，会向每个已存账号的服务商查询用量。自动检查需要电脑保持唤醒。|Mientras Account Switcher esté abierto, consulta el uso con el proveedor de cada cuenta guardada. Mantén el equipo activo para las comprobaciones automáticas.|Account Switcher खुला रहने पर हर सहेजे गए खाते के सेवा प्रदाता से उपयोग की जानकारी लें। अपने आप जाँच करने के लिए कंप्यूटर चालू रखें।
desktopMonitorConsent|Background refresh is on. Account Switcher checks usage with the provider for each saved account. Turn it off in Settings.|L’aggiornamento in background è attivo. Account Switcher verifica le quote con il fornitore di ogni account salvato. Puoi disattivarlo in Impostazioni.|后台刷新已开启。Account Switcher 会向每个已存账号的服务商查询用量。可在设置中关闭。|La actualización en segundo plano está activa. Account Switcher consulta el uso con el proveedor de cada cuenta guardada. Puedes desactivarla en Ajustes.|बैकग्राउंड रिफ़्रेश चालू है। Account Switcher हर सहेजे गए खाते के प्रदाता से उपयोग की जानकारी लेता है। आप इसे सेटिंग में बंद कर सकते हैं।
desktopCompanion|Keep Account Switcher open for wallpapers, the tray icon and the floating widget.|Tieni aperto Account Switcher per gli sfondi, l’icona di notifica e il widget mobile.|请保持 Account Switcher 运行，以使用壁纸、托盘图标和悬浮小组件。|Mantén abierto Account Switcher para usar los fondos, el icono de la bandeja y el widget flotante.|वॉलपेपर, ट्रे आइकन और फ़्लोटिंग विजेट के लिए Account Switcher खुला रखें।
dashboard|Dashboard|Pannello|仪表盘|Panel|डैशबोर्ड
openDashboard|Open dashboard|Apri pannello|打开仪表盘|Abrir panel|डैशबोर्ड खोलें
sidePanel|Open side panel|Apri pannello laterale|打开侧边栏|Abrir panel lateral|साइड पैनल खोलें
switchPreferences|Switch preferences|Preferenze di cambio|切换偏好|Preferencias de cambio|बदलने की प्राथमिकताएँ
switchHint|For confirmed Codex switches in this browser. The countdown works in the dashboard only.|Per i cambi di Codex confermati in questo browser. Il conto alla rovescia è disponibile solo nella dashboard.|仅适用于在此浏览器中确认的 Codex 切换。倒计时只在仪表盘中可用。|Para cambios de Codex confirmados en este navegador. La cuenta atrás solo funciona en el panel principal.|इस ब्राउज़र में पुष्टि के बाद होने वाले Codex बदलावों के लिए। उलटी गिनती सिर्फ़ डैशबोर्ड पर चलती है।
switchPreferenceError|Couldn’t save this preference in Chrome.|Impossibile salvare la preferenza in Chrome.|无法在 Chrome 中保存此偏好。|No se pudo guardar esta preferencia en Chrome.|Chrome में यह प्राथमिकता सहेजी नहीं जा सकी।
discardDraft|Discard unsaved changes before leaving this page?|Vuoi eliminare le modifiche non salvate prima di uscire?|离开此页面并放弃未保存的更改？|¿Descartar los cambios sin guardar antes de salir de esta página?|पेज छोड़ने से पहले बिना सहेजे बदलाव हटाएँ?
discard|Discard changes|Ignora modifiche|放弃更改|Descartar cambios|बदलाव हटाएँ
short5|5h|5h|5 小时|5h|5 घं॰
short7|7d|7g|7 天|7d|7 दिन
short30|30d|30g|30 天|30d|30 दिन
shortSearch|Search|Cerca|搜索|Buscar|खोजें
shortPrevious|Switch back|Torna|切回|Volver|पिछला खाता
insights|Usage|Utilizzo|用量|Uso|उपयोग
analytics|Usage history|Cronologia utilizzo|用量历史|Historial de uso|उपयोग का इतिहास
overview|Overview|Panoramica|概览|Resumen|सारांश
smart|Smart Switch|Cambio smart|智能切换|Cambio inteligente|स्मार्ट स्विच
smartHelp|Ranks available Codex accounts by their remaining limits. Refresh first if usage has changed.|Ordina gli account Codex per quote residue. Aggiorna se i consumi sono cambiati.|按剩余额度对可用的 Codex 账号排序。用量变化后请先刷新。|Ordena las cuentas de Codex por cuota disponible. Actualiza si ha cambiado el uso.|बचे हुए कोटे के आधार पर Codex खाते दिखते हैं। उपयोग बदला हो तो पहले अपडेट करें।
best|Best available|Migliore disponibile|推荐账号|Mejor opción|सर्वोत्तम उपलब्ध
noBest|No other Codex account has fresh, available usage. Refresh or add an account.|Nessun altro account Codex ha quote disponibili aggiornate. Aggiorna o aggiungi un account.|暂无额度可用且数据最新的其他 Codex 账号。请刷新或添加账号。|No hay otra cuenta de Codex con cuota actualizada disponible. Actualiza o añade una cuenta.|दूसरे Codex खाते का ताज़ा और उपलब्ध कोटा नहीं मिला। अपडेट करें या खाता जोड़ें।
pick|Switch to|Passa a|切换至|Cambiar a|इस पर जाएँ
ranking|Available accounts|Account disponibili|可用账号|Cuentas disponibles|उपलब्ध खाते
health|Account status|Stato account|账号状态|Estado de cuenta|खाते की स्थिति
ready|Ready|Pronto|可用|Lista|तैयार
expired|Expired|Scaduto|已过期|Caducada|समाप्त
exhausted|Limit reached|Limite raggiunto|已达上限|Límite alcanzado|सीमा पूरी
error|Check sign-in|Verifica accesso|检查登录|Revisa el acceso|लॉगिन जाँचें
unknown|Not checked|Non verificato|未检查|Sin comprobar|जाँचा नहीं गया
duplicate|Other profiles share this email. Check the workspace and give each profile a distinct name.|Altri profili hanno questa email. Verifica l’area di lavoro e usa nomi distinti.|其他账号使用相同邮箱。请检查工作区并分别命名。|Hay otros perfiles con el mismo correo. Comprueba los espacios y pon nombres distintos.|इस ईमेल की दूसरी प्रोफ़ाइल है। कार्यक्षेत्र जाँचें और अलग नाम रखें।
relogin|Check this login in Codex or add it again through browser sign-in.|Verifica l’accesso in Codex o aggiungilo di nuovo dal browser.|请在 Codex 检查登录，或在浏览器重新登录。|Verifica la sesión en Codex o vuelve a añadirla desde el navegador.|Codex में लॉगिन जाँचें या ब्राउज़र से दोबारा जोड़ें।
launch|Launch Codex|Apri Codex|启动 Codex|Abrir Codex|Codex खोलें
launchOn|Open Codex if closed|Apri Codex se chiuso|若已关闭则启动 Codex|Abrir Codex si está cerrado|Codex बंद हो तो खोलें
savedAccounts|Saved accounts|Account salvati|已保存账号|Cuentas guardadas|सहेजे खाते
masked|Profile|Profilo|账号|Perfil|प्रोफ़ाइल
privacy|Hide personal details|Nascondi dati personali|隐藏个人信息|Ocultar datos personales|निजी जानकारी छिपाएँ
privacyHint|Masks names, email addresses, photos and folders in this interface. It does not lock your profiles.|Nasconde nomi, email, foto e cartelle qui. Non blocca i profili.|隐藏此处的姓名、邮箱、照片和文件夹。不会锁定资料。|Oculta nombres, correos, fotos y carpetas en la interfaz. No bloquea tus perfiles.|यहाँ नाम, ईमेल, तस्वीरें और फ़ोल्डर छिपते हैं। प्रोफ़ाइल लॉक नहीं होती।
showIdentity|Show personal details|Mostra dati personali|显示个人信息|Mostrar datos personales|निजी जानकारी दिखाएँ
layout|Layout|Layout|布局|Diseño|लेआउट
comfortable|Comfortable|Comodo|舒适|Cómodo|आरामदायक
compact|Compact|Compatto|紧凑|Compacto|कॉम्पैक्ट
glass|Transparency|Trasparenza|透明度|Transparencia|पारदर्शिता
blur|Background blur|Sfocatura|背景模糊|Desenfoque|बैकग्राउंड ब्लर
personalize|Personalize|Personalizza|个性化|Personalizar|रूप बदलें
label|Display name|Nome visualizzato|显示名称|Nombre visible|दिखने वाला नाम
folder|Folder|Cartella|文件夹|Carpeta|फ़ोल्डर
folders|All folders|Tutte le cartelle|所有文件夹|Todas las carpetas|सभी फ़ोल्डर
noFolder|Unfiled|Senza cartella|未分类|Sin carpeta|बिना फ़ोल्डर
avatar|Profile photo|Foto profilo|头像|Foto de perfil|प्रोफ़ाइल फ़ोटो
wallpaper|Wallpaper|Sfondo|壁纸|Fondo|वॉलपेपर
upload|Upload|Carica|上传|Subir|अपलोड
clear|Clear|Rimuovi|清除|Quitar|हटाएँ
accent|Accent color|Colore principale|强调色|Color de acento|मुख्य रंग
extract|Match image|Abbina all’immagine|取自图片|Usar color de imagen|तस्वीर का रंग
contrastHint|High opacity can make text hard to read. Use the eye button to hide all pictures.|Con l’opacità alta il testo può essere difficile da leggere. Usa l’occhio per nascondere le immagini.|高不透明度可能影响阅读。点击眼睛图标可隐藏所有图片。|La opacidad alta dificulta la lectura. Pulsa el ojo para ocultar las imágenes.|ज़्यादा अपारदर्शिता से पढ़ना मुश्किल हो सकता है। सभी तस्वीरें छिपाने के लिए आँख का बटन दबाएँ।
delaySwitch|Give me 10 seconds to cancel|Dammi 10 secondi per annullare|留出 10 秒以便取消|Dame 10 segundos para cancelar|रद्द करने के लिए 10 सेकंड दें
intensity|Opacity|Opacità|不透明度|Opacidad|अपारदर्शिता
overlay|Show image over Codex|Mostra immagine su Codex|在 Codex 窗口叠加图片|Mostrar imagen sobre Codex|Codex पर तस्वीर दिखाएँ
overlayHint|On Windows the image covers visible parts of Codex, even behind other apps. Clicks pass through. Lower the opacity to keep text clear.|Su Windows l’immagine copre le parti visibili di Codex anche dietro altre app. I clic passano attraverso l’immagine. Riduci l’opacità per leggere meglio.|在 Windows 上，即使其他应用位于前台，图片仍覆盖 Codex 的可见区域。点击可穿透。请调低不透明度以保持文字清晰。|En Windows la imagen cubre las partes visibles de Codex incluso detrás de otras aplicaciones. Los clics pasan a través de la imagen. Baja la opacidad para leer mejor.|Windows पर तस्वीर Codex के दिखने वाले हिस्से पर रहती है, भले ही दूसरी ऐप सामने हो। क्लिक सामान्य रूप से काम करते हैं। साफ़ पढ़ने के लिए अपारदर्शिता घटाएँ।
matchTheme|Match Codex colors|Abbina colori Codex|匹配 Codex 配色|Adaptar colores de Codex|Codex के रंग मिलाएँ
matchHint|Applies native colors when you next switch to this account. Saving the style keeps your current login.|Applica i colori nativi al prossimo passaggio a questo account. Il salvataggio mantiene l’accesso attuale.|下次切换至此账号时应用原生配色。保存外观不会更改登录。|Aplica colores nativos al volver a esta cuenta. Guardar mantiene tu sesión actual.|अगली बार इस खाते पर आने पर रंग लागू होंगे। सहेजने से लॉगिन नहीं बदलेगा।
preview|Codex preview|Anteprima Codex|Codex 预览|Vista previa de Codex|Codex प्रीव्यू
previewLine|What are we building today?|Cosa creiamo oggi?|今天想做什么？|¿Qué creamos hoy?|आज क्या बनाएँ?
sample|Sample|Esempio|示例|Ejemplo|नमूना
grove|Grove|Bosco|雾林|Bosque|वन
aurora|Aurora|Aurora|极光|Aurora|ध्रुव ज्योति
summit|Summit|Vetta|山峰|Cumbre|शिखर
tide|Tide|Marea|海潮|Marea|लहर
dune|Dune|Duna|沙丘|Duna|टीला
photoHelp|Choose a JPEG, PNG or WebP up to 16 MB. Images are resized on this device.|Scegli JPEG, PNG o WebP fino a 16 MB. Le immagini vengono ridimensionate qui.|选择 16 MB 以内的 JPEG、PNG 或 WebP。图片仅在本机缩放。|Elige JPEG, PNG o WebP de hasta 16 MB. Se redimensiona en este equipo.|16 MB तक JPEG, PNG या WebP चुनें। आकार इसी डिवाइस पर बदलता है।
badPhoto|Couldn’t read this image. Try a smaller JPEG, PNG or WebP.|Impossibile leggere l’immagine. Prova JPEG, PNG o WebP più piccolo.|图片无法读取，请换用较小的 JPEG、PNG 或 WebP。|No se pudo leer la imagen. Prueba un JPEG, PNG o WebP más pequeño.|तस्वीर नहीं खुली। छोटी JPEG, PNG या WebP आज़माएँ।
saved|Saved|Salvato|已保存|Guardado|सहेजा गया
slot|Shortcut slot|Scorciatoia|快捷键位|Atajo|शॉर्टकट
shortcuts|Keyboard shortcuts|Scorciatoie da tastiera|键盘快捷键|Atajos de teclado|कीबोर्ड शॉर्टकट
shortcutHint|Assign a number in Personalize, then bind its key in Chrome. Select Global there to use it outside Chrome.|Assegna un numero in Personalizza, poi un tasto in Chrome. Seleziona Globale per usarlo fuori da Chrome.|在个性化中分配编号，再在 Chrome 里绑定快捷键。选择全局可在 Chrome 外使用。|Asigna un número en Personalizar y elige su tecla en Chrome. Usa Global para usarlo fuera de Chrome.|रूप बदलें में नंबर चुनें। Chrome में उसकी कुंजी तय करें। Chrome के बाहर इस्तेमाल के लिए Global चुनें।
shortcutMiss|No available profile for this shortcut.|Nessun profilo disponibile per questa scorciatoia.|此快捷键没有可用账号。|No hay un perfil disponible para este atajo.|इस शॉर्टकट के लिए कोई उपलब्ध प्रोफ़ाइल नहीं।
quick|One-click switching|Cambio con un clic|一键切换|Cambio con un clic|एक क्लिक में बदलें
quickWarn|Switch buttons and shortcuts can restart Codex immediately, interrupting work. Forced exit stays off.|Pulsanti e scorciatoie possono riavviare subito Codex e interrompere il lavoro. La chiusura forzata resta disattivata.|切换按钮或快捷键可立即重启 Codex 并中断工作。不会强制退出。|Los botones y atajos pueden reiniciar Codex al instante e interrumpir tareas. El cierre forzado seguirá desactivado.|बटन और शॉर्टकट Codex तुरंत रीस्टार्ट करके काम रोक सकते हैं। बलपूर्वक बंद करना बंद रहेगा।
autoSwitch|Switch at zero quota|Cambia a quota esaurita|额度耗尽时切换|Cambiar al agotar cuota|कोटा शून्य होने पर बदलें
autoWarn|A background check that finds an exhausted Codex account may switch to an available one and restart Codex. Tasks can stop. The connector won’t force a shutdown.|Se un controllo rileva quota esaurita può cambiare account e riavviare Codex. Le attività potrebbero interrompersi. Nessuna chiusura forzata.|后台检查发现 Codex 额度耗尽时，可能切换到可用账号并重启 Codex。任务可能中断，不会强制退出。|Si una comprobación detecta una cuenta de Codex sin cuota, puede cambiar a otra y reiniciar Codex. Las tareas pueden detenerse. No se fuerza el cierre.|बैकग्राउंड जाँच में Codex खाते का कोटा खत्म होने पर खाता बदल सकता है और Codex रीस्टार्ट हो सकता है। काम रुक सकता है। बलपूर्वक बंद नहीं होगा।
turnOn|Enable|Attiva|启用|Activar|चालू करें
desktop|Desktop|Desktop|桌面|Escritorio|डेस्कटॉप
tray|System tray icon|Icona area di notifica|系统托盘图标|Icono de bandeja|ट्रे आइकन
widget|Floating usage widget|Widget utilizzo|悬浮用量组件|Indicador flotante|फ़्लोटिंग उपयोग विजेट
companionHint|The local Windows companion draws wallpapers and shows the tray icon or widget when enabled.|Il componente Windows gestisce sfondi, icona e widget quando sono attivi.|Windows 本机助手可按需显示壁纸、托盘图标和组件。|El asistente local de Windows dibuja fondos y muestra el icono o indicador cuando se activan.|Windows का स्थानीय सहायक वॉलपेपर, ट्रे आइकन और विजेट चालू होने पर दिखाता है।
startCompanion|Start companion|Avvia assistente|启动助手|Iniciar asistente|सहायक शुरू करें
stopCompanion|Stop companion|Ferma assistente|停止助手|Detener asistente|सहायक रोकें
restoreProject|Open startup folder|Apri cartella di avvio|打开启动文件夹|Abrir carpeta de inicio|स्टार्टअप फ़ोल्डर खोलें
project|Startup folder|Cartella di avvio|启动文件夹|Carpeta inicial|स्टार्टअप फ़ोल्डर
chooseFolder|Choose startup folder|Scegli cartella di avvio|选择启动文件夹|Elegir carpeta inicial|स्टार्टअप फ़ोल्डर चुनें
clearFolder|Clear folder|Rimuovi cartella|清除选择|Quitar carpeta|फ़ोल्डर हटाएँ
projectHint|Choose a folder in each account’s details. On launch or switch, Codex opens a new chat there. Running tasks cannot resume this way.|Scegli una cartella nei dettagli dell’account. All’avvio o al cambio Codex vi apre una nuova chat. Le attività non riprendono.|在每个账号详情选择文件夹。启动或切换后，Codex 在该目录打开新对话，不会恢复运行中的任务。|Elige una carpeta en cada cuenta. Al abrir o cambiar, Codex crea un chat allí. Las tareas en curso no se reanudan.|खाते की जानकारी में फ़ोल्डर चुनें। खोलने या खाता बदलने पर उसमें नई चैट खुलेगी। चल रहे टास्क फिर शुरू नहीं होंगे।
selectedFolder|Folder selected|Cartella selezionata|已选择文件夹|Carpeta seleccionada|फ़ोल्डर चुना गया
windowsOnly|Available with the Windows connector|Disponibile con il connettore Windows|需要 Windows 连接器|Disponible con el conector de Windows|Windows कनेक्टर के साथ उपलब्ध
autoUpdate|Verified downloads|Download verificati|已验证的下载|Descargas verificadas|सत्यापित डाउनलोड
downloadPermission|Allow Chrome downloads for verified updates.|Consenti i download per gli aggiornamenti verificati.|请允许 Chrome 下载已验证的更新。|Permite descargas de Chrome para actualizaciones verificadas.|सत्यापित अपडेट के लिए Chrome डाउनलोड की अनुमति दें।
downloadNote|Available on signed releases only. You still approve the Windows installer.|Solo per versioni firmate. Conferma comunque il programma di installazione.|仅限已签名的版本。运行安装程序仍需您确认。|Solo para versiones firmadas. Aún debes aprobar el instalador.|केवल हस्ताक्षरित संस्करणों पर। Windows इंस्टॉलर की पुष्टि आपको करनी होगी।

thirty|30 days|30 giorni|30 天|30 días|30 दिन
day|Day|Giorno|日|Día|दिन
week|Week|Settimana|周|Semana|सप्ताह
month|Month|Mese|月|Mes|महीना
allUsage|Average remaining|Quota media residua|平均剩余额度|Promedio restante|औसत शेष
meanHint|Each percentage averages the Codex profiles reporting that period. Their limits stay separate.|Ogni valore è la media dei profili Codex per il periodo. Le quote restano separate.|每个百分比为报告该周期的 Codex 账号平均值。各账号额度独立。|Cada porcentaje promedia los perfiles de Codex con datos en ese periodo. Las cuotas son independientes.|हर अवधि का औसत उसे दिखाने वाले Codex खातों से है। सीमाएँ अलग रहती हैं।
ofProfiles|profiles|profili|个账号|perfiles|प्रोफ़ाइल
timeline|Recent switches|Cambi recenti|最近切换|Cambios recientes|हाल के बदलाव
noHistory|Refresh usage over time to see a trend.|Aggiorna le quote nel tempo per vedere l’andamento.|多次刷新用量后可查看趋势。|Actualiza el uso varias veces para ver una tendencia.|रुझान के लिए समय के साथ उपयोग अपडेट करें।
noResets|No upcoming resets reported.|Nessun ripristino previsto.|暂无重置时间。|No hay reinicios previstos.|रीसेट की जानकारी नहीं।
nextResets|Upcoming resets|Prossimi ripristini|即将重置|Próximos reinicios|आगामी रीसेट
calendar|Reset calendar|Calendario dei ripristini|重置日历|Calendario de reinicios|रीसेट कैलेंडर
upcoming|Upcoming|In arrivo|即将到来|Próximos|आगामी
today|Today|Oggi|今天|Hoy|आज
previousMonth|Previous month|Mese precedente|上个月|Mes anterior|पिछला महीना
nextMonth|Next month|Mese successivo|下个月|Mes siguiente|अगला महीना
noEvents|No resets on this date.|Nessun ripristino in questa data.|这一天没有重置。|No hay reinicios este día.|इस तारीख को कोई रीसेट नहीं।
emptyTimeline|Your switches will appear here.|Vedrai qui i cambi di account.|切换记录将显示在此。|Los cambios aparecerán aquí.|खाता बदलने का इतिहास यहाँ दिखेगा।
outlook|Time to limit|Tempo al limite|预计耗尽时间|Tiempo hasta el límite|सीमा तक समय
estimate|Estimated at your recent pace. Usage and reset times can change.|Stima al ritmo recente. Uso e ripristini possono cambiare.|按近期速度估算。用量和重置时间可能变化。|Estimación según tu ritmo reciente. El uso y los reinicios pueden cambiar.|हाल की रफ़्तार से अनुमान। उपयोग और रीसेट समय बदल सकते हैं।
learnMore|View details|Mostra dettagli|查看详情|Ver detalles|जानकारी देखें
moreData|Waiting for comparable readings in this usage period.|In attesa di dati confrontabili nel periodo.|等待该周期内可比较的用量数据。|Esperando lecturas comparables en este periodo.|इस अवधि के तुलनीय आँकड़ों का इंतज़ार है।
due|Check now|Verifica ora|立即检查|Comprobar|जाँचें
latest|Latest|Ultimo|最新|Último|नवीनतम
limitHistory|Remaining quota|Quota residua|剩余额度|Cuota restante|बचा कोटा
range|Time range|Periodo|时间范围|Periodo|समयावधि
details|Details|Dettagli|详情|Detalles|विवरण
security|Security & backups|Sicurezza e backup|安全与备份|Seguridad y copias|सुरक्षा और बैकअप
lock|Lock profiles|Blocca profili|锁定账号|Bloquear perfiles|प्रोफ़ाइल लॉक करें
locked|Profiles locked|Profili bloccati|已锁定账号|Perfiles bloqueados|प्रोफ़ाइल लॉक हैं
unlock|Unlock|Sblocca|解锁|Desbloquear|अनलॉक
pinTitle|Account Switcher PIN|PIN di Account Switcher|Account Switcher PIN|PIN de Account Switcher|Account Switcher पिन
newPin|New PIN|Nuovo PIN|新 PIN|Nuevo PIN|नया पिन
currentPin|Current PIN|PIN attuale|当前 PIN|PIN actual|मौजूदा पिन
repeatPin|Repeat PIN|Ripeti PIN|重复 PIN|Repetir PIN|पिन दोहराएँ
badPin|Use 6 to 12 digits.|Usa da 6 a 12 cifre.|请输入 6 至 12 位数字。|Usa de 6 a 12 dígitos.|6 से 12 अंक भरें।
mismatch|The entries don’t match.|I valori non corrispondono.|两次输入不一致。|Los valores no coinciden.|दोनों मेल नहीं खाते।
pinHint|Use 6 to 12 digits to lock Account Switcher. This protects access here only. Keep a separate encrypted backup.|Usa da 6 a 12 cifre per bloccare solo Account Switcher. Conserva un backup cifrato separato.|用 6 至 12 位数字锁定 Account Switcher。仅保护此处的访问。请另存加密备份。|Usa de 6 a 12 dígitos para bloquear solo Account Switcher. Conserva una copia cifrada aparte.|6 से 12 अंकों का पिन सिर्फ़ Account Switcher पर लागू है। अलग एन्क्रिप्टेड बैकअप रखें।
enablepin|Set a PIN|Crea PIN|设置 PIN|Crear PIN|पिन सेट करें
changepin|Change PIN|Modifica PIN|更改 PIN|Cambiar PIN|पिन बदलें
disablepin|Remove PIN|Rimuovi PIN|移除 PIN|Quitar PIN|पिन हटाएँ
removePinHint|Removing your PIN also disables Windows Hello and automatic locking.|Rimuovere il PIN disattiva Windows Hello e blocco automatico.|移除 PIN 将同时停用 Windows Hello 和自动锁定。|Quitar el PIN también desactiva Windows Hello y el bloqueo automático.|पिन हटाने पर Windows Hello और ऑटो लॉक बंद होंगे।
idle|Lock after inactivity|Blocco per inattività|空闲后锁定|Bloquear al estar inactivo|निष्क्रियता पर लॉक
minutes|min|min|分钟|min|मिनट
hello|Windows Hello|Windows Hello|Windows Hello|Windows Hello|Windows Hello
helloUnlock|Use Windows Hello|Usa Windows Hello|使用 Windows Hello|Usar Windows Hello|Windows Hello इस्तेमाल करें
helloHelp|Windows asks for a fingerprint, face or device PIN. Your Account Switcher PIN remains available.|Windows richiede impronta, volto o PIN del dispositivo. Puoi ancora usare il PIN dell’app.|Windows 会要求指纹、面容或设备 PIN。仍可使用 Account Switcher PIN。|Windows pide huella, cara o PIN del equipo. Mantienes tu PIN de Account Switcher.|Windows फ़िंगरप्रिंट, चेहरा या डिवाइस पिन माँगता है। Account Switcher का पिन भी काम करेगा।
encrypt|Encrypt saved logins|Cifra accessi salvati|加密保存的登录|Cifrar sesiones guardadas|सहेजे लॉगिन एन्क्रिप्ट करें
encrypted|Saved logins encrypted|Accessi salvati cifrati|登录已加密|Sesiones cifradas|लॉगिन एन्क्रिप्टेड हैं
encryptHelp|Protects saved copies with Windows data protection for your Windows user. Your active Codex login stays in its own location. Encrypt before setting a PIN.|Cifra le copie per l’utente Windows. L’accesso attivo di Codex resta nella sua cartella. Occorre prima di impostare il PIN.|使用 Windows 数据保护加密当前用户的已保存副本。Codex 当前登录保留原处。请先加密再设置 PIN。|Protege copias guardadas para tu usuario de Windows. La sesión activa de Codex sigue en su carpeta. Cifra antes de establecer el PIN.|सहेजी कॉपियाँ इस Windows उपयोगकर्ता के लिए एन्क्रिप्ट होंगी। सक्रिय Codex लॉगिन अपनी जगह रहेगा। पिन से पहले एन्क्रिप्ट करें।
localSecurity|Local protection|Protezione locale|本机保护|Protección local|स्थानीय सुरक्षा
backup|Encrypted backup|Backup cifrato|加密备份|Copia cifrada|एन्क्रिप्टेड बैकअप
export|Create backup|Crea backup|创建备份|Crear copia|बैकअप बनाएँ
restore|Restore backup|Ripristina backup|恢复备份|Restaurar copia|बैकअप वापस लाएँ
backupHint|Use 12 or more characters. Store this password separately. A new encrypted backup replaces the previous local backup.|Usa almeno 12 caratteri e conserva la password a parte. Un nuovo backup cifrato sostituisce quello locale precedente.|至少使用 12 个字符。请另存密码。新的加密备份会替换旧的本机备份。|Usa 12 caracteres o más y guarda la contraseña aparte. Una nueva copia cifrada sustituye a la anterior en este equipo.|कम से कम 12 अक्षर रखें। पासवर्ड अलग सँभालें। नया एन्क्रिप्टेड बैकअप पुरानी स्थानीय कॉपी की जगह लेगा।
restoreHint|Restore only into an empty store. Afterwards save your current login again. Your active Codex login stays unchanged.|Ripristina solo in un archivio vuoto. Salva di nuovo l’accesso attuale. L’accesso Codex in uso rimane invariato.|只能恢复至空存储。恢复后请重新保存当前登录。Codex 当前登录不变。|Restaura solo en un almacén vacío. Vuelve a guardar la sesión actual. La sesión activa de Codex no cambia.|केवल खाली स्टोर में बहाल करें। बाद में मौजूदा साइन-इन दोबारा सहेजें। चालू Codex लॉगिन नहीं बदलेगा।
password|Backup password|Password di backup|备份密码|Contraseña de copia|बैकअप पासवर्ड
repeatPassword|Repeat password|Ripeti password|重复密码|Repetir contraseña|पासवर्ड दोहराएँ
badPass|Use at least 12 characters and at most 256 bytes.|Usa almeno 12 caratteri e massimo 256 byte.|至少 12 个字符，不超过 256 字节。|Usa 12 caracteres o más y hasta 256 bytes.|12 अक्षर या अधिक और 256 बाइट तक रखें।
wipe|Erase local profiles|Cancella profili locali|清除本机账号|Borrar perfiles locales|स्थानीय प्रोफ़ाइल मिटाएँ
wipeHint|This removes all saved profiles and preferences. Your active login and exported backup stay in place. Type ERASE to confirm.|Elimina tutti i profili e le preferenze salvati. Accesso attivo e backup esportato restano. Scrivi ERASE per confermare.|这将删除所有已保存的账号和偏好。保留当前登录和导出的备份。输入 ERASE 确认。|Quita perfiles y preferencias guardados. Tu sesión activa y copia exportada se conservan. Escribe ERASE para confirmar.|सभी सहेजी प्रोफ़ाइल और प्राथमिकताएँ मिटेंगी। सक्रिय साइन-इन और निर्यात किया बैकअप रहेंगे। पुष्टि के लिए ERASE लिखें।
eraseConfirm|Type ERASE|Scrivi ERASE|输入 ERASE|Escribe ERASE|ERASE लिखें
diagnostics|Connection check|Verifica connessione|连接诊断|Diagnóstico|कनेक्शन जाँच
repair|Repair connection|Ripara connessione|修复连接|Reparar conexión|कनेक्शन ठीक करें
repairHint|Register the local connector for this Chrome extension again. If Chrome cannot connect at all, run your verified setup file again.|Registra di nuovo il connettore per questa estensione. Se la connessione è assente, esegui di nuovo il programma verificato.|重新为此 Chrome 扩展注册本机连接器。完全无法连接时请重新运行已验证的安装程序。|Vuelve a registrar el conector para esta extensión. Si no hay conexión, ejecuta de nuevo el instalador verificado.|इस एक्सटेंशन के लिए कनेक्टर फिर रजिस्टर करें। कनेक्शन न हो तो सत्यापित सेटअप दोबारा चलाएँ।
report|Download local report|Scarica report locale|下载本机报告|Descargar informe local|लोकल रिपोर्ट डाउनलोड
reportHint|Includes version and check results only. Review it before sharing. Nothing is sent automatically.|Solo versione e risultati. Controlla prima di condividere. Nessun invio automatico.|仅含版本和检查结果。分享前请审核。不会自动发送。|Solo incluye versión y resultados. Revísalo antes de compartir. Nada se envía automáticamente.|सिर्फ़ संस्करण और जाँच नतीजे। साझा करने से पहले देखें। अपने आप कुछ नहीं भेजा जाएगा।
dcli|Codex CLI|Codex CLI|Codex CLI|Codex CLI|Codex CLI
ddesktop|Codex Desktop|Codex Desktop|Codex Desktop|Codex Desktop|Codex Desktop
dregistered|Registration|Registrazione|注册状态|Registro|पंजीकरण
dorigin|Extension ID|ID estensione|扩展 ID|ID de extensión|एक्सटेंशन आईडी
ddata|Local store|Archivio locale|本机存储|Datos locales|लोकल स्टोर
dversion|Connector version|Versione connettore|连接器版本|Versión del conector|कनेक्टर संस्करण
dbackup|Backup present|Backup presente|已有备份|Copia disponible|बैकअप उपलब्ध
dcompanion|Companion running|Assistente attivo|助手正在运行|Asistente activo|सहायक चालू है
dhosted|Signed downloads|Download firmati|已签名下载|Descargas firmadas|हस्ताक्षरित डाउनलोड
dprotected|Encrypted|Cifrato|已加密|Cifrado|एन्क्रिप्टेड
yes|Yes|Sì|是|Sí|हाँ
no|No|No|否|No|नहीं
guide|Move your accounts|Trasferisci gli account|迁移账号|Trasladar cuentas|खाते लाएँ
guide1|Quit your old account manager. Avoid running two switchers on the same login.|Chiudi il vecchio gestore. Evita due gestori sullo stesso accesso.|先退出旧账号管理器。避免两个工具同时操作同一登录。|Cierra el gestor anterior. Evita usar dos gestores para la misma sesión.|पुराना खाता प्रबंधक बंद करें। एक साइन-इन के लिए दो स्विचर साथ न चलाएँ।
guide2|Choose Save current login to keep the account already active on this computer.|Scegli Salva accesso attuale per registrare l’account attivo sul computer.|选择保存当前登录，保留这台电脑上使用的账号。|Elige Guardar sesión actual para registrar la cuenta activa en este equipo.|इस कंप्यूटर पर चालू खाता रखने के लिए मौजूदा साइन-इन सहेजें।
guide3|Sign in with the browser for every other account or workspace. Complete any verification requested by the provider.|Per ogni altro account o area di lavoro accedi dal browser e completa le verifiche.|其他账号或工作区请逐个通过浏览器登录并完成验证。|Inicia sesión en el navegador por cada cuenta o espacio adicional. Completa la verificación del proveedor.|हर दूसरे खाते या कार्यक्षेत्र के लिए ब्राउज़र से साइन इन करें। प्रदाता की जाँच पूरी करें।
guide4|Refresh usage, check the account names and save your work before switching.|Aggiorna le quote, verifica gli account e salva il lavoro prima del cambio.|切换前请刷新用量、核对账号并保存工作。|Actualiza el uso, confirma las cuentas y guarda tu trabajo antes de cambiar.|बदलने से पहले उपयोग अपडेट करें, नाम जाँचें और काम सहेजें।
getStarted|Get started|Inizia|开始|Empezar|शुरू करें
discardChanges|Opening a new tab discards unsaved edits here.|Aprendo una nuova scheda perderai le modifiche non salvate.|打开新标签页将放弃此处未保存的更改。|Al abrir una pestaña nueva se descartarán los cambios sin guardar.|नया टैब खोलने पर यहाँ के बिना सहेजे बदलाव हट जाएँगे।
codexOnly|Desktop appearance and keyboard shortcuts are available for Codex accounts only.|Aspetto del desktop e scorciatoie da tastiera sono disponibili solo per gli account Codex.|仅 Codex 账号可设置桌面外观和键盘快捷键。|La apariencia del escritorio y los atajos de teclado solo están disponibles para cuentas de Codex.|डेस्कटॉप की दिखावट और कीबोर्ड शॉर्टकट केवल Codex खातों में उपलब्ध हैं।
shortcutTip|Press / to search and Esc to go back.|Premi / per cercare ed Esc per tornare indietro.|按 / 搜索，Esc 返回。|Pulsa / para buscar y Esc para volver.|खोज के लिए / और वापस जाने के लिए Esc दबाएँ।
`).trim().split('\n').filter(Boolean).map(line=>{const [key,...values]=line.split('|');return [key,values];}));
