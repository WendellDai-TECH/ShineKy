import {computed, ref} from 'vue'

export type PreviewLanguage = 'zh' | 'en' | 'ja' | 'ko' | 'de' | 'es' | 'fr'

export interface PreviewMessages {
  windowTitle: string
  copyPathTitle: string
  openDefaultTitle: string
  closeTitle: string
  loading: string
  close: string
  emptyHint: string
  folder: string
  parentFolder: string
  truncated: string
  archiveHint: string
  binaryHint: string
  unsupportedHint: string
  openDefault: string
  switching: string
  zoomHint: string
  markdownHint: string
  fontHint: string
  officeHint: string
  mdLoading: string
  mdFailed: string
  officeLoading: string
  officeTooLarge: string
  officeFailed: string
  fontLoadError: string
  fontSize: string
  fontPlaceholder: string
  pinTitle: string
  unpinTitle: string
  archiveLabel: string
  archiveEmpty: string
  archiveError: string
  archiveSummary: string
  colName: string
  colModified: string
  colType: string
  colSize: string
  fileWord: string
  csvEmpty: string
  csvTruncated: string
  csvHint: string
}

const ZH: PreviewMessages = {
  windowTitle: '预览',
  copyPathTitle: '复制路径 (Ctrl+C)',
  openDefaultTitle: '用默认程序打开 (Enter)',
  closeTitle: '关闭 (Esc)',
  loading: '加载中…',
  close: '关闭',
  emptyHint: '在资源管理器中选中文件后按下预览快捷键',
  folder: '文件夹',
  parentFolder: '↰ 上一级',
  truncated: '仅显示前 {count} 项',
  archiveHint: '压缩包内容预览将在后续版本提供',
  binaryHint: '可执行文件不提供内容预览',
  unsupportedHint: '该类型暂不支持预览',
  openDefault: '用默认程序打开',
  switching: '{current} / {total} · ↑↓ 切换',
  zoomHint: '滚轮缩放 · 0 复位',
  markdownHint: 'Markdown',
  fontHint: '字体样张',
  officeHint: 'Office',
  mdLoading: '加载中…',
  mdFailed: '无法渲染该 Markdown 文件',
  officeLoading: '正在解析文档…',
  officeTooLarge: '文件过大，无法预览',
  officeFailed: '文档解析失败，可能已损坏或使用了不支持的特性',
  fontLoadError: '无法加载字体：{error}',
  fontSize: '字号',
  fontPlaceholder: '输入自定义文字…',
  pinTitle: '固定并置顶',
  unpinTitle: '取消固定',
  archiveLabel: '压缩包',
  archiveEmpty: '压缩包是空的',
  archiveError: '无法读取压缩包：{error}',
  archiveSummary: '{count} 个文件 · 解压大小 {size}',
  colName: '名称',
  colModified: '修改日期',
  colType: '类型',
  colSize: '大小',
  fileWord: '文件',
  csvEmpty: 'CSV 文件为空',
  csvTruncated: '仅显示前 {rows} 行 / {cols} 列',
  csvHint: 'CSV 表格',
}

const EN: PreviewMessages = {
  windowTitle: 'Preview',
  copyPathTitle: 'Copy path (Ctrl+C)',
  openDefaultTitle: 'Open with default app (Enter)',
  closeTitle: 'Close (Esc)',
  loading: 'Loading…',
  close: 'Close',
  emptyHint: 'Select a file in Explorer and press the preview shortcut',
  folder: 'Folder',
  parentFolder: '↰ Parent folder',
  truncated: 'Showing the first {count} items',
  archiveHint: 'Archive preview is coming in a later version',
  binaryHint: 'Executable files cannot be previewed',
  unsupportedHint: 'This file type cannot be previewed yet',
  openDefault: 'Open with default app',
  switching: '{current} / {total} · ↑↓ to switch',
  zoomHint: 'Wheel to zoom · 0 to reset',
  markdownHint: 'Markdown',
  fontHint: 'Font specimen',
  officeHint: 'Office',
  mdLoading: 'Loading…',
  mdFailed: 'Could not render this Markdown file',
  officeLoading: 'Parsing document…',
  officeTooLarge: 'The file is too large to preview',
  officeFailed: 'Could not parse the document; it may be damaged or use unsupported features',
  fontLoadError: 'Could not load the font: {error}',
  fontSize: 'Size',
  fontPlaceholder: 'Type custom text…',
  pinTitle: 'Pin on top',
  unpinTitle: 'Unpin',
  archiveLabel: 'Archive',
  archiveEmpty: 'This archive is empty',
  archiveError: 'Could not read the archive: {error}',
  archiveSummary: '{count} files · {size} uncompressed',
  colName: 'Name',
  colModified: 'Date modified',
  colType: 'Type',
  colSize: 'Size',
  fileWord: 'File',
  csvEmpty: 'This CSV file is empty',
  csvTruncated: 'Showing first {rows} rows / {cols} columns',
  csvHint: 'CSV table',
}

const JA: PreviewMessages = {
  windowTitle: 'プレビュー',
  copyPathTitle: 'パスをコピー (Ctrl+C)',
  openDefaultTitle: '既定のアプリで開く (Enter)',
  closeTitle: '閉じる (Esc)',
  loading: '読み込み中…',
  close: '閉じる',
  emptyHint: 'エクスプローラーでファイルを選択し、プレビューのショートカットを押してください',
  folder: 'フォルダー',
  parentFolder: '↰ 上の階層',
  truncated: '先頭の {count} 項目のみ表示',
  archiveHint: 'アーカイブのプレビューは今後のバージョンで提供予定です',
  binaryHint: '実行ファイルの内容はプレビューできません',
  unsupportedHint: 'この種類のファイルはまだプレビューできません',
  openDefault: '既定のアプリで開く',
  switching: '{current} / {total} · ↑↓ で切り替え',
  zoomHint: 'ホイールで拡大縮小 · 0 でリセット',
  markdownHint: 'Markdown',
  fontHint: 'フォント見本',
  officeHint: 'Office',
  mdLoading: '読み込み中…',
  mdFailed: 'この Markdown ファイルを表示できません',
  officeLoading: '文書を解析中…',
  officeTooLarge: 'ファイルが大きすぎるためプレビューできません',
  officeFailed: '文書を解析できません。破損しているか、未対応の機能を使用している可能性があります',
  fontLoadError: 'フォントを読み込めません：{error}',
  fontSize: 'サイズ',
  fontPlaceholder: '文字を入力…',
  pinTitle: '固定して最前面に表示',
  unpinTitle: '固定を解除',
  archiveLabel: 'アーカイブ',
  archiveEmpty: 'このアーカイブは空です',
  archiveError: 'アーカイブを読み込めません：{error}',
  archiveSummary: '{count} ファイル · 展開サイズ {size}',
  colName: '名前',
  colModified: '更新日時',
  colType: '種類',
  colSize: 'サイズ',
  fileWord: 'ファイル',
  csvEmpty: 'この CSV ファイルは空です',
  csvTruncated: '先頭 {rows} 行 / {cols} 列のみ表示',
  csvHint: 'CSV テーブル',
}

const KO: PreviewMessages = {
  windowTitle: '미리보기',
  copyPathTitle: '경로 복사 (Ctrl+C)',
  openDefaultTitle: '기본 앱으로 열기 (Enter)',
  closeTitle: '닫기 (Esc)',
  loading: '불러오는 중…',
  close: '닫기',
  emptyHint: '탐색기에서 파일을 선택한 뒤 미리보기 단축키를 누르세요',
  folder: '폴더',
  parentFolder: '↰ 상위 폴더',
  truncated: '처음 {count}개 항목만 표시',
  archiveHint: '압축 파일 미리보기는 다음 버전에서 제공됩니다',
  binaryHint: '실행 파일의 내용은 미리 볼 수 없습니다',
  unsupportedHint: '이 형식은 아직 미리 볼 수 없습니다',
  openDefault: '기본 앱으로 열기',
  switching: '{current} / {total} · ↑↓ 전환',
  zoomHint: '휠로 확대/축소 · 0 초기화',
  markdownHint: 'Markdown',
  fontHint: '글꼴 샘플',
  officeHint: 'Office',
  mdLoading: '불러오는 중…',
  mdFailed: '이 Markdown 파일을 렌더링할 수 없습니다',
  officeLoading: '문서를 분석하는 중…',
  officeTooLarge: '파일이 너무 커서 미리 볼 수 없습니다',
  officeFailed: '문서를 분석할 수 없습니다. 손상되었거나 지원하지 않는 기능이 포함되어 있을 수 있습니다',
  fontLoadError: '글꼴을 불러올 수 없습니다: {error}',
  fontSize: '크기',
  fontPlaceholder: '사용자 지정 텍스트 입력…',
  pinTitle: '고정 및 항상 위',
  unpinTitle: '고정 해제',
  archiveLabel: '압축 파일',
  archiveEmpty: '압축 파일이 비어 있습니다',
  archiveError: '압축 파일을 읽을 수 없습니다: {error}',
  archiveSummary: '{count}개 파일 · 압축 해제 크기 {size}',
  colName: '이름',
  colModified: '수정한 날짜',
  colType: '유형',
  colSize: '크기',
  fileWord: '파일',
  csvEmpty: 'CSV 파일이 비어 있습니다',
  csvTruncated: '처음 {rows}행 / {cols}열만 표시',
  csvHint: 'CSV 표',
}

const DE: PreviewMessages = {
  windowTitle: 'Vorschau',
  copyPathTitle: 'Pfad kopieren (Ctrl+C)',
  openDefaultTitle: 'Mit Standard-App öffnen (Enter)',
  closeTitle: 'Schließen (Esc)',
  loading: 'Wird geladen…',
  close: 'Schließen',
  emptyHint: 'Datei im Explorer auswählen und das Vorschau-Kürzel drücken',
  folder: 'Ordner',
  parentFolder: '↰ Übergeordneter Ordner',
  truncated: 'Nur die ersten {count} Einträge werden angezeigt',
  archiveHint: 'Die Archivvorschau folgt in einer späteren Version',
  binaryHint: 'Ausführbare Dateien können nicht angezeigt werden',
  unsupportedHint: 'Dieser Dateityp kann noch nicht angezeigt werden',
  openDefault: 'Mit Standard-App öffnen',
  switching: '{current} / {total} · ↑↓ zum Wechseln',
  zoomHint: 'Mausrad zum Zoomen · 0 zum Zurücksetzen',
  markdownHint: 'Markdown',
  fontHint: 'Schriftmuster',
  officeHint: 'Office',
  mdLoading: 'Wird geladen…',
  mdFailed: 'Diese Markdown-Datei konnte nicht dargestellt werden',
  officeLoading: 'Dokument wird analysiert…',
  officeTooLarge: 'Die Datei ist zu groß für eine Vorschau',
  officeFailed: 'Das Dokument konnte nicht analysiert werden; es ist möglicherweise beschädigt oder nutzt nicht unterstützte Funktionen',
  fontLoadError: 'Schriftart konnte nicht geladen werden: {error}',
  fontSize: 'Größe',
  fontPlaceholder: 'Eigenen Text eingeben…',
  pinTitle: 'Anheften und im Vordergrund halten',
  unpinTitle: 'Lösen',
  archiveLabel: 'Archiv',
  archiveEmpty: 'Dieses Archiv ist leer',
  archiveError: 'Archiv konnte nicht gelesen werden: {error}',
  archiveSummary: '{count} Dateien · {size} entpackt',
  colName: 'Name',
  colModified: 'Änderungsdatum',
  colType: 'Typ',
  colSize: 'Größe',
  fileWord: 'Datei',
  csvEmpty: 'Diese CSV-Datei ist leer',
  csvTruncated: 'Nur die ersten {rows} Zeilen / {cols} Spalten werden angezeigt',
  csvHint: 'CSV-Tabelle',
}

const ES: PreviewMessages = {
  windowTitle: 'Vista previa',
  copyPathTitle: 'Copiar ruta (Ctrl+C)',
  openDefaultTitle: 'Abrir con la app predeterminada (Enter)',
  closeTitle: 'Cerrar (Esc)',
  loading: 'Cargando…',
  close: 'Cerrar',
  emptyHint: 'Selecciona un archivo en el Explorador y pulsa el atajo de vista previa',
  folder: 'Carpeta',
  parentFolder: '↰ Carpeta superior',
  truncated: 'Mostrando los primeros {count} elementos',
  archiveHint: 'La vista previa de archivos comprimidos llegará en una versión posterior',
  binaryHint: 'Los archivos ejecutables no se pueden previsualizar',
  unsupportedHint: 'Este tipo de archivo aún no se puede previsualizar',
  openDefault: 'Abrir con la app predeterminada',
  switching: '{current} / {total} · ↑↓ para cambiar',
  zoomHint: 'Rueda para ampliar · 0 para restablecer',
  markdownHint: 'Markdown',
  fontHint: 'Muestra de fuente',
  officeHint: 'Office',
  mdLoading: 'Cargando…',
  mdFailed: 'No se pudo renderizar este archivo Markdown',
  officeLoading: 'Analizando documento…',
  officeTooLarge: 'El archivo es demasiado grande para previsualizarlo',
  officeFailed: 'No se pudo analizar el documento; puede estar dañado o usar funciones no admitidas',
  fontLoadError: 'No se pudo cargar la fuente: {error}',
  fontSize: 'Tamaño',
  fontPlaceholder: 'Escribe texto personalizado…',
  pinTitle: 'Fijar siempre encima',
  unpinTitle: 'Desfijar',
  archiveLabel: 'Archivo comprimido',
  archiveEmpty: 'Este archivo comprimido está vacío',
  archiveError: 'No se pudo leer el archivo comprimido: {error}',
  archiveSummary: '{count} archivos · {size} descomprimido',
  colName: 'Nombre',
  colModified: 'Fecha de modificación',
  colType: 'Tipo',
  colSize: 'Tamaño',
  fileWord: 'Archivo',
  csvEmpty: 'Este archivo CSV está vacío',
  csvTruncated: 'Mostrando las primeras {rows} filas / {cols} columnas',
  csvHint: 'Tabla CSV',
}

const FR: PreviewMessages = {
  windowTitle: 'Aperçu',
  copyPathTitle: 'Copier le chemin (Ctrl+C)',
  openDefaultTitle: "Ouvrir avec l'application par défaut (Enter)",
  closeTitle: 'Fermer (Esc)',
  loading: 'Chargement…',
  close: 'Fermer',
  emptyHint: 'Sélectionnez un fichier dans l’Explorateur puis appuyez sur le raccourci d’aperçu',
  folder: 'Dossier',
  parentFolder: '↰ Dossier parent',
  truncated: 'Affichage des {count} premiers éléments',
  archiveHint: 'L’aperçu des archives arrivera dans une version ultérieure',
  binaryHint: 'Les fichiers exécutables ne peuvent pas être prévisualisés',
  unsupportedHint: 'Ce type de fichier ne peut pas encore être prévisualisé',
  openDefault: "Ouvrir avec l'application par défaut",
  switching: '{current} / {total} · ↑↓ pour changer',
  zoomHint: 'Molette pour zoomer · 0 pour réinitialiser',
  markdownHint: 'Markdown',
  fontHint: 'Spécimen de police',
  officeHint: 'Office',
  mdLoading: 'Chargement…',
  mdFailed: 'Impossible de rendre ce fichier Markdown',
  officeLoading: 'Analyse du document…',
  officeTooLarge: 'Le fichier est trop volumineux pour être prévisualisé',
  officeFailed: 'Impossible d’analyser le document ; il est peut-être endommagé ou utilise des fonctionnalités non prises en charge',
  fontLoadError: 'Impossible de charger la police : {error}',
  fontSize: 'Taille',
  fontPlaceholder: 'Saisissez votre texte…',
  pinTitle: 'Épingler au-dessus',
  unpinTitle: 'Désépingler',
  archiveLabel: 'Archive',
  archiveEmpty: 'Cette archive est vide',
  archiveError: 'Impossible de lire l’archive : {error}',
  archiveSummary: '{count} fichiers · {size} décompressé',
  colName: 'Nom',
  colModified: 'Date de modification',
  colType: 'Type',
  colSize: 'Taille',
  fileWord: 'Fichier',
  csvEmpty: 'Ce fichier CSV est vide',
  csvTruncated: 'Affichage des {rows} premières lignes / {cols} colonnes',
  csvHint: 'Tableau CSV',
}

const TABLES: Record<PreviewLanguage, PreviewMessages> = {
  zh: ZH,
  en: EN,
  ja: JA,
  ko: KO,
  de: DE,
  es: ES,
  fr: FR,
}

export function detectPreviewLanguage(tag = navigator.language || 'zh'): PreviewLanguage {
  const lower = tag.toLowerCase()
  if (lower.startsWith('zh')) return 'zh'
  if (lower.startsWith('en')) return 'en'
  if (lower.startsWith('ja')) return 'ja'
  if (lower.startsWith('ko')) return 'ko'
  if (lower.startsWith('de')) return 'de'
  if (lower.startsWith('es')) return 'es'
  if (lower.startsWith('fr')) return 'fr'
  return 'en'
}

export const previewLanguage = ref<PreviewLanguage>(detectPreviewLanguage())

export function setPreviewLanguagePreference(preference: string | undefined): void {
  if (preference && preference !== 'system' && preference in TABLES) {
    previewLanguage.value = preference as PreviewLanguage
    return
  }
  previewLanguage.value = detectPreviewLanguage()
}

export const previewT = computed<PreviewMessages>(() => ({
  ...ZH,
  ...TABLES[previewLanguage.value],
}))

export function previewFormat(
  template: string,
  params: Record<string, string | number>,
): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) =>
    Object.prototype.hasOwnProperty.call(params, key) ? String(params[key]) : match,
  )
}
