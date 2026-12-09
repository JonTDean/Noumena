{{- define "noumena-server.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" -}}
{{- end -}}

{{- define "noumena-server.fullname" -}}
{{- printf "%s-%s" .Release.Name (include "noumena-server.name" .) | trunc 63 | trimSuffix "-" -}}
{{- end -}}
