import 'server-only';
import {
  nativeSupplierBillCreate,
  nativeSupplierBillDetail,
  nativeSupplierBillEdit,
  nativeSupplierBillPost,
  nativeSupplierBillVoid,
} from '@erpx/finance-ui/public/server';

export {
  nativeSupplierBillCreate,
  nativeSupplierBillDetail,
  nativeSupplierBillEdit,
  nativeSupplierBillPost,
  nativeSupplierBillVoid,
};

/** Native-owned finance supplier-bill client (successor: finance-ui native-supplier-bill). */
export const financeSupplierBill = {
  create: nativeSupplierBillCreate,
  detail: nativeSupplierBillDetail,
  edit: nativeSupplierBillEdit,
  post: nativeSupplierBillPost,
  void: nativeSupplierBillVoid,
};
