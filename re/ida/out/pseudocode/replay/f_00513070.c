// string '%sreplay.%s' @ 0059e55b
int sub_513070()
{
  int result; // eax
  const char *v1; // eax
  int v2; // eax
  int v3; // ecx
  _BYTE v4[256]; // [esp+0h] [ebp-108h] BYREF
  int v5; // [esp+100h] [ebp-8h]
  int v6; // [esp+104h] [ebp-4h]

  result = sub_513030();
  if ( result != 0 )
  {
    v1 = (const char *)sub_4FC9D0(1);
    sprintf_(v4, "%sreplay.%s", v1, aRp4_8);
    if ( dword_8290A0 == 0 )
      dword_82909C = dword_853B5C;
    qmemcpy(dword_8295EC, &dword_7C3C04, 6308);
    dword_82A5CC = 2;
    if ( dword_7C3C00 != 1 || dword_7C4BF4 == 4 )
      v2 = 0;
    else
      v2 = dword_7C3C00;
    dword_82AE90 = v2;
    dword_82AE94 = dword_82909C;
    sub_4C6CC0(dword_8295EC);
    sub_4C6F40(dword_8295EC);
    result = sub_551720();
    if ( dword_7C4BF4 == 4 )
    {
      result = fopen_(v3, aRb_11);
      v5 = result;
      if ( result != 0 )
      {
        sub_512F40(v5, 167596);
        return fclose_();
      }
    }
    else if ( dword_7C3C00 == 1 )
    {
      result = fopen_(v3, aRb_12);
      v6 = result;
      if ( result != 0 )
      {
        sub_4C66B0(v6, 167596, result);
        return fclose_();
      }
    }
  }
  return result;
}
