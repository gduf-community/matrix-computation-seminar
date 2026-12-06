param([switch]$Check)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$catalog = @(Import-Csv -LiteralPath (Join-Path $projectRoot '资料总表.csv') -Encoding utf8)
$resources = @(foreach ($resource in $catalog) {
    foreach ($route in ($resource.讲次 -split ';')) {
        if ($route -notmatch '^(?:[1-9]|1[0-4])$') { throw "无效讲次：$route" }
        $copy = $resource.PSObject.Copy()
        $copy.讲次 = $route
        $copy
    }
})
$groups = @($resources | Group-Object 讲次)
if ($groups.Count -ne 14 -or @($groups | Where-Object { $_.Name -notmatch '^(?:[1-9]|1[0-4])$' }).Count -ne 0) {
    throw '新增资料必须覆盖编号 1–14 的全部路线。'
}

$changed = 0
foreach ($group in $groups) {
    $routeNumber = [int]$group.Name
    $directories = @(Get-ChildItem -LiteralPath (Join-Path $projectRoot 'routes') -Directory |
        Where-Object { $_.Name -like ('{0:D2}-*' -f $routeNumber) })
    if ($directories.Count -ne 1) { throw "路线 $routeNumber 必须且只能对应一个目录。" }

    $readmePath = Join-Path $directories[0].FullName 'README.md'
    $content = [IO.File]::ReadAllText($readmePath).Replace("`r`n", "`n")
    $startMarker = '<!-- resources:start -->'
    $endMarker = '<!-- resources:end -->'
    $start = $content.IndexOf($startMarker, [StringComparison]::Ordinal)
    $end = $content.IndexOf($endMarker, [StringComparison]::Ordinal)
    if ($start -lt 0 -or $end -le $start) { throw "$readmePath 缺少正确的资料区块标记。" }

    $lines = [Collections.Generic.List[string]]::new()
    $lines.Add('本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。')
    foreach ($resource in $group.Group) {
        $lines.Add('')
        $lines.Add('### ' + $resource.资料编号 + ' · ' + $resource.名称)
        $lines.Add('')
        $details = '- 类型：' + $resource.类型
        if ($resource.年份) { $details += '；年份：' + $resource.年份 }
        $lines.Add($details + '。')
        $lines.Add('- 阅读要求：' + $resource.阅读要求 + '；获取方式：' + $resource.获取方式 + '。')
        if ($resource.作者) { $lines.Add('- 作者：' + $resource.作者 + '。') }
        $links = @()
        if ($resource.网址) { $links += '[来源](<' + $resource.网址 + '>)' }
        if ($resource.PDF直链) { $links += '[PDF](<' + $resource.PDF直链 + '>)' }
        if ($links.Count -gt 0) { $lines.Add('- 链接：' + ($links -join ' · ')) }
        if ($resource.下载文件名) {
            $lines.Add('- 本地文件名：`materials/' + $resource.下载文件名 + '`')
        }
        if ($resource.备注) { $lines.Add('- 阅读定位 / 备注：' + $resource.备注) }
    }

    $prefix = $content.Substring(0, $start + $startMarker.Length)
    $suffix = $content.Substring($end)
    $updated = $prefix + "`n`n" + ($lines -join "`n") + "`n`n" + $suffix
    if ($content -cne $updated) {
        if ($Check) { throw "$readmePath 的资料索引已过期，请运行 scripts/sync-resources.ps1。" }
        [IO.File]::WriteAllText($readmePath, $updated, [Text.UTF8Encoding]::new($false))
        $changed++
    }
}
Write-Output "已检查 14 条路线、$($catalog.Count) 项新增资料、$($resources.Count) 处讲次引用；更新 $changed 个索引。"
