#!/usr/bin/env bash
# Measure only MatrixScr, leaving Android settings and current screen untouched.
set -euo pipefail
export PATH="$HOME/Android/sdk/platform-tools:$PATH"
seconds=${1:-10}
[[ $seconds =~ ^[1-9][0-9]*$ ]] || exit 2
adb "${DEVICE:--d}" shell sh -s "$seconds" <<'PHONE'
#!/system/bin/sh
pid=$(pidof dev.matrixscr)
[ -n "$pid" ] || exit 2
if dumpsys dreams |grep -q 'mCurrentDreamName=.*matrixscr'; then pattern='SurfaceView - Sys2023:dream'; else pattern='SurfaceView.*matrixscr'; fi
layer=$(dumpsys SurfaceFlinger --list |grep -E "$pattern" |grep -v 'Background for'|tail -1)
echo "layer=$layer"
readcpu(){ cat /proc/$pid/stat |awk '{print $14+$15}'; }
cpu=$(readcpu)
start=$(cut -d' ' -f1 /proc/uptime)
sleep ${1:-5}
end=$(cut -d' ' -f1 /proc/uptime)
echo "$cpu $(readcpu) $start $end $(getconf CLK_TCK)"|awk '{print "CPU%",100*($2-$1)/($4-$3)/$5}'
if [ -n "$layer" ]; then
dumpsys SurfaceFlinger --latency "$layer" |awk 'NF==3 && $2>0 && $2<9e18 {if(!n) first=$2; else if ($2-last>max) max=$2-last; last=$2;n++} END{if(n>1) print "fps",(n-1)*1e9/(last-first),"frames",n,"max_gap_ms",max/1e6}'
fi
dumpsys meminfo dev.matrixscr|grep -E 'TOTAL PSS|TOTAL +[0-9]+'|tail -1
dumpsys battery|grep -E 'temperature:|level:|Charge counter|status:'
dumpsys thermalservice|grep 'Thermal Status'
date
PHONE
