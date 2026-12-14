FROM nginx:1.31.11-alpine
COPY default.conf /etc/nginx/conf.d/default.conf
COPY --from=spec asyncapi.json /usr/share/nginx/html/asyncapi.json
