using System.Text;
using Android.App;
using Android.Content;
using Android.Content.PM;
using Android.OS;
using Android.Views;
using AndroidX.Activity;
using AndroidX.Core.View;
using SilentNotes.Platforms;
using SilentNotes.Services;
using static Android.Views.ViewTreeObserver;

namespace SilentNotes
{
    [Activity(
        Label = "SilentNotes",
        Theme = "@style/Maui.SplashTheme",
        MainLauncher = true,
        LaunchMode = LaunchMode.SingleTask,
        Exported = true,
        ConfigurationChanges = ConfigChanges.ScreenSize | ConfigChanges.Orientation)]
    public class MainActivity : MauiAppCompatActivity, IOnPreDrawListener
    {
        private readonly ApplicationEventHandler _applicationEventHandler = new ApplicationEventHandler();
        public Guid Id { get; } = Guid.NewGuid();
        private Android.Views.View _contentView;
        private volatile bool _splashScreenCanBeClosed = false;
        private BackPressedHandler _backPressedHandler;

        protected override void OnCreate(Bundle savedInstanceState)
        {
            base.OnCreate(savedInstanceState);
            AndroidX.Activity.EdgeToEdge.Enable(this);

            // Delay closing of splash screen until app is ready:
            // https://developer.android.com/develop/ui/views/launch/splash-screen#suspend-drawing
            var messenger = Ioc.Instance.GetService<IMessengerService>();
            messenger.Register<MainLayoutReadyMessage>(
                this, (recipient, message) => OnMainLayoutReady());
            _contentView = FindViewById<Android.Views.View>(Android.Resource.Id.Content);
            _contentView.ViewTreeObserver.AddOnPreDrawListener(this);

            _applicationEventHandler.OnCreate(this);

            // Workaround: for more info see ImeInsetsListener.OnApplyWindowInsets(...).
            if (System.OperatingSystem.IsAndroidVersionAtLeast(35))
            {
                ViewCompat.SetOnApplyWindowInsetsListener(_contentView, new ImeInsetsListener());
            }

            _backPressedHandler = new BackPressedHandler(this);
            OnBackPressedDispatcher.AddCallback(this, _backPressedHandler);
        }

        protected override void OnNewIntent(Intent intent)
        {
            base.OnNewIntent(intent);
            _applicationEventHandler.OnNewIntent(intent);
        }

        protected override void OnResume()
        {
            base.OnResume();
            _applicationEventHandler.OnResume(this);
        }

        protected override void OnPause()
        {
            _applicationEventHandler.OnPause(this);
            base.OnPause();
        }

        protected override void OnStop()
        {
            _applicationEventHandler.OnStop(this);
            base.OnStop();
        }
        protected override void OnDestroy()
        {
            _applicationEventHandler.OnDestroy(this);
            base.OnDestroy();
        }

        protected override void OnActivityResult(int requestCode, Result resultCode, Intent data)
        {
            base.OnActivityResult(requestCode, resultCode, data);
            _applicationEventHandler.OnActivityResult(this, requestCode, resultCode, data);
        }

        private void OnMainLayoutReady()
        {
            var messenger = Ioc.Instance.GetService<IMessengerService>();
            messenger.Unregister<MainLayoutReadyMessage>(this); // This is a one time event.

            _splashScreenCanBeClosed = true;
            _applicationEventHandler.OnMainLayoutReady();
        }

        /// <summary>
        /// By overwriting this method, we can keep the splashscreen open until the application is
        /// ready, avoiding unnecessary flickering.
        /// </summary>
        /// <returns>Returns true if the app is ready and the splash screen can be closed.</returns>
        public bool OnPreDraw()
        {
            if (_splashScreenCanBeClosed)
            {
                _contentView.ViewTreeObserver.RemoveOnPreDrawListener(this);
                return true;
            }
            return false;
        }

        /// <summary>
        /// Implements Androids OnApplyWindowInsetsListener.
        /// </summary>
        /// <remarks>
        /// See also the declaration of SafeAreaEdges in: <see cref="MainPage.MainPage"/>.
        /// </remarks>
        private class ImeInsetsListener : Java.Lang.Object, IOnApplyWindowInsetsListener
        {
            public WindowInsetsCompat OnApplyWindowInsets(Android.Views.View view, WindowInsetsCompat insets)
            {
                // Workaround: From Android 15+, the SafeAreaEdges="All" seems not to work correctly
                // on emulators anymore, the app-bar is moved outside of the visible area, making it
                // impossible to apply formattings. Thus we take care of the soft keyboard inset
                // ourselves, by declaring SafeAreaEdges="Container" instead of "All".
                var keyboardInset = insets.GetInsets(WindowInsetsCompat.Type.Ime());
                var systemBarsInset = insets.GetInsets(WindowInsetsCompat.Type.SystemBars());

                // Only shrink the content by the part of the keyboard that exceeds the system bar.
                int bottomInset = Math.Max(0, keyboardInset.Bottom - systemBarsInset.Bottom);
                view.SetPadding(0, 0, 0, bottomInset);

                // Don't consume, MAUI still pads for the system bars (SafeAreaEdges="Container").
                return insets;
            }
        }

        /// <summary>
        /// Implements Androids <see cref="OnBackPressedCallback"/>.
        /// Handles the back button press event by closing open menus or dialogs, navigating to
        /// a previous page if available, or exiting the application.
        /// </summary>
        private class BackPressedHandler : OnBackPressedCallback
        {
            private readonly MainActivity _activity;

            /// <summary>
            /// Initializes a new instance of the <see cref="BackPressedHandler"/> class.
            /// </summary>
            /// <param name="activity">The owner activity.</param>
            public BackPressedHandler(MainActivity activity)
                : base(true)
            {
                _activity = activity;
            }

            /// <inheritdoc/>
            public override void HandleOnBackPressed()
            {
                // Ask the page to close currently open menus and dialogs.
                var message = new BackButtonPressedMessage { Handled = false };
                var messenger = Ioc.Instance.GetService<IMessengerService>();
                messenger.Send(message);
                if (message.Handled)
                    return;

                // Navigate backwards to the page which is defined by the current page. If the
                // back route is null, the application will be closed.
                if (!string.IsNullOrEmpty(message.BackRoute))
                {
                    var navigation = Ioc.Instance.GetService<INavigationService>();
                    navigation.NavigateTo(message.BackRoute);
                    return;
                }

                // Default action, close the app
                Enabled = false;
                _activity.OnBackPressedDispatcher.OnBackPressed();
                Enabled = true;
            }
        }
    }
}
