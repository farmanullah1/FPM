using System.Windows.Controls;

namespace PCManager.Views;

public partial class AppUpdatesView : UserControl
{
    public AppUpdatesView()
    {
        InitializeComponent();
    }

    public void HidePopOut() => PageHeader.PopOutKey = string.Empty;
}
