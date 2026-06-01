import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { chineseProvidersApi } from "@/lib/api/chineseProviders";
import type {
  ChineseProviderAppType,
  ChineseProviderConfig,
} from "@/lib/types/chinese-provider";

export const chineseProviderKeys = {
  all: ["chineseProviders"] as const,
  list: () => [...chineseProviderKeys.all, "list"] as const,
  proxyBindings: () => [...chineseProviderKeys.all, "proxyBindings"] as const,
  failoverBindings: () =>
    [...chineseProviderKeys.all, "failoverBindings"] as const,
  activation: (providerId: string, appType: ChineseProviderAppType) =>
    [...chineseProviderKeys.all, "activation", providerId, appType] as const,
};

export const useChineseProvidersQuery = () =>
  useQuery({
    queryKey: chineseProviderKeys.list(),
    queryFn: () => chineseProvidersApi.list(),
  });

export const useChineseProviderProxyBindingsQuery = () =>
  useQuery({
    queryKey: chineseProviderKeys.proxyBindings(),
    queryFn: () => chineseProvidersApi.listProxyBindings(),
  });

export const useChineseProviderFailoverBindingsQuery = () =>
  useQuery({
    queryKey: chineseProviderKeys.failoverBindings(),
    queryFn: () => chineseProvidersApi.listFailoverBindings(),
  });

export const useCreateChineseProviderMutation = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (config: ChineseProviderConfig) => chineseProvidersApi.add(config),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: chineseProviderKeys.list(),
      });
    },
  });
};

export const useTestChineseProviderMutation = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (providerId: string) => chineseProvidersApi.test(providerId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({
        queryKey: chineseProviderKeys.list(),
      });
    },
  });
};

export const useActivateChineseProviderMutation = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      providerId,
      appType,
    }: {
      providerId: string;
      appType: ChineseProviderAppType;
    }) => chineseProvidersApi.activate(providerId, appType),
    onSuccess: async (_, variables) => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: chineseProviderKeys.list(),
        }),
        queryClient.invalidateQueries({
          queryKey: chineseProviderKeys.proxyBindings(),
        }),
        queryClient.invalidateQueries({
          queryKey: chineseProviderKeys.activation(
            variables.providerId,
            variables.appType,
          ),
        }),
      ]);
    },
  });
};
