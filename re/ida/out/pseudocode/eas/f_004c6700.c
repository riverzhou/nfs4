int __usercall sub_4C6700@<eax>(int result@<eax>, int a2@<ecx>)
{
  int v2; // ecx

  if ( result != 0 )
  {
    plib_free_(a2, &unk_782ED8);
    result = plib_free_(1, &unk_784780);
    dword_7C3C00 = v2;
  }
  return result;
}
