import('./pkg/yewchat.js').then(async (module) => {
    await module.default();
    module.run_app();
});
