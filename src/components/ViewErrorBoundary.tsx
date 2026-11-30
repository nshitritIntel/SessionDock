import { Component, type ReactNode } from "react";

interface ViewErrorBoundaryProps {
  children: ReactNode;
  fallback: ReactNode;
}

interface ViewErrorBoundaryState {
  failed: boolean;
}

export class ViewErrorBoundary extends Component<ViewErrorBoundaryProps, ViewErrorBoundaryState> {
  state: ViewErrorBoundaryState = { failed: false };

  static getDerivedStateFromError(): ViewErrorBoundaryState {
    return { failed: true };
  }

  render() {
    return this.state.failed ? this.props.fallback : this.props.children;
  }
}
