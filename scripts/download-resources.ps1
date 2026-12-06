# 下载新清单中的 PDF，复用已有文件；在线资料和课程仓库只记录链接。
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$resources = @(Import-Csv -LiteralPath (Join-Path $projectRoot '资料总表.csv') -Encoding utf8)
$index = 0
$plan = foreach ($resource in $resources) {
  foreach ($route in ($resource.讲次 -split ';')) {
    if ($route -notmatch '^(?:[1-9]|1[0-4])$') { throw "无效讲次：$route" }
    $directories = @(Get-ChildItem -LiteralPath (Join-Path $projectRoot 'routes') -Directory |
        Where-Object { $_.Name -like ('{0:D2}-*' -f [int]$route) })
    if ($directories.Count -ne 1) { throw "路线 $route 必须对应一个目录。" }
    $fileName = $resource.下载文件名
    if (-not $fileName -and $resource.PDF直链) {
        $fileName = [IO.Path]::GetFileName(([uri]$resource.PDF直链).AbsolutePath)
    }
    if ($fileName -and ($fileName -cne [IO.Path]::GetFileName($fileName) -or $fileName -notlike '*.pdf')) {
        throw "不支持的 PDF 文件名：$fileName"
    }
    [pscustomobject]@{
        Index = $index
        Id = $resource.资料编号
        Route = [int]$route
        Reading = $resource.阅读要求
        Policy = $resource.获取方式
        Type = $resource.类型
        Title = $resource.名称
        Source = $resource.网址
        Url = $resource.PDF直链
        File = if ($fileName) { 'routes/' + $directories[0].Name + '/materials/' + $fileName } else { '' }
    }
    $index++
  }
}

$results = $plan | Group-Object Url | ForEach-Object -ThrottleLimit 4 -Parallel {
  $cachedFile = $null
  foreach ($item in $_.Group) {
    $result = [ordered]@{
        Index = $item.Index; Id = $item.Id; Route = $item.Route; Type = $item.Type; Title = $item.Title
        Reading = $item.Reading; Policy = $item.Policy
        Source = $item.Source; Url = $item.Url; File = $item.File
        Status = ''; Bytes = 0; SHA256 = ''; Detail = ''
    }
    if ($item.Policy -eq '仅保存链接') {
        $result.Status = 'link_only'
        $result.Detail = '入口与阅读定位保存在各讲索引和阅读指南，不下载站点、代码仓库或视频。'
    } elseif (-not $item.Url -and (-not $item.File -or
        -not (Test-Path -LiteralPath (Join-Path $using:projectRoot $item.File)))) {
        $result.Status = 'missing_pdf_url'
    } else {
        $destination = Join-Path $using:projectRoot $item.File
        $temporary = $destination + '.part'
        try {
            $existed = Test-Path -LiteralPath $destination
            $copied = $false
            if (-not $existed) {
                if ($cachedFile) {
                    [IO.File]::Copy($cachedFile, $temporary)
                    $copied = $true
                } else {
                    Invoke-WebRequest -Uri $item.Url -OutFile $temporary -TimeoutSec 120 -MaximumRedirection 10 -ErrorAction Stop |
                        Out-Null
                }
            }
            $candidate = if ($existed) { $destination } else { $temporary }
            $stream = [IO.File]::OpenRead($candidate)
            try {
                $header = [byte[]]::new(5)
                $null = $stream.Read($header, 0, $header.Length)
                $tailLength = [int][Math]::Min(4096, $stream.Length)
                $null = $stream.Seek(-$tailLength, [IO.SeekOrigin]::End)
                $tail = [byte[]]::new($tailLength)
                $null = $stream.Read($tail, 0, $tail.Length)
                if ([Text.Encoding]::ASCII.GetString($header) -cne '%PDF-' -or
                    -not [Text.Encoding]::ASCII.GetString($tail).Contains('%%EOF')) {
                    throw '响应不是完整 PDF，未保存为正式资料文件。'
                }
            } finally { $stream.Dispose() }
            if (-not $existed) { [IO.File]::Move($temporary, $destination) }
            $result.Status = if ($existed) { 'existing' } elseif ($copied) { 'copied' } else { 'downloaded' }
            $cachedFile = $destination
            $result.Bytes = (Get-Item -LiteralPath $destination).Length
            $result.SHA256 = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash
        } catch {
            $result.Status = 'failed'
            $result.Detail = $_.Exception.Message
        } finally {
            if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary -Force }
        }
        Write-Host ("[{0:D2}] {1} {2}: {3}" -f $item.Route, $item.Id, $result.Status, $item.Title)
    }
    [pscustomobject]$result
  }
}
if (@($results).Count -ne @($plan).Count) { throw '下载结果数量不完整，未写入记录。' }
$results | Sort-Object Index | Export-Csv -LiteralPath (Join-Path $projectRoot 'docs/open-material-downloads.csv') -NoTypeInformation -Encoding utf8
$results | Group-Object Status | Select-Object Name,Count | Format-Table -AutoSize
