FROM node:24-slim AS packages
WORKDIR /app
COPY package.json package-lock.json ./

FROM packages AS runtime-packages
RUN --mount=type=cache,target=/root/.npm npm ci --omit=dev --no-audit --no-fund

FROM packages AS build
RUN --mount=type=cache,target=/root/.npm npm ci --no-audit --no-fund
COPY . .
# Settings are read when the server starts, so one image serves every environment. The build only checks that they exist.
RUN API_URL=http://unset.invalid PROXY_SECRET=unset SUPABASE_URL=http://unset.invalid PUBLIC_API_URL=http://unset.invalid \
    PUBLIC_SUPABASE_URL=http://unset.invalid PUBLIC_SUPABASE_PUBLISHABLE_KEY=unset npm run build

FROM node:24-slim
ENV NODE_ENV=production PORT=3000
WORKDIR /app
COPY --from=runtime-packages /app/node_modules ./node_modules
COPY --from=build /app/build ./build
COPY --from=build /app/package.json ./
USER node
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s CMD ["node", "-e", "fetch('http://127.0.0.1:'+(process.env.PORT||3000)+'/robots.txt').then(r=>process.exit(r.ok?0:1),()=>process.exit(1))"]
CMD ["node", "build"]
